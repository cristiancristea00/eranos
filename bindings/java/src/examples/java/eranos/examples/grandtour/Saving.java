package eranos.examples.grandtour;

import static eranos.examples.Report.check;
import static eranos.examples.Report.printTable;
import static eranos.examples.Report.section;
import static eranos.examples.grandtour.Tour.groupFailure;
import static eranos.examples.grandtour.Tour.message;
import static eranos.examples.grandtour.Tour.refusal;

import eranos.EranosException;
import eranos.ExpenseGroup;
import eranos.ExpenseGroupFailure;
import eranos.PaymentAccount;
import eranos.PaymentAccountDetails;
import eranos.examples.grandtour.Tables.LoadRow;
import eranos.examples.grandtour.Tour.Categories;
import eranos.examples.grandtour.Tour.People;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Section 12 of the tour: the group saved as JSON, loaded again, and refused when changed. */
final class Saving {
    private Saving() {}

    /** A change to the saved form, and the text it makes of it. */
    private record Tampering(String change, String text) {}

    /** {@code text} with its first {@code found} replaced by {@code replacement}. */
    private static String replaceFirst(
            final String text, final String found, final String replacement) {
        return text.replaceFirst(Pattern.quote(found), Matcher.quoteReplacement(replacement));
    }

    static void savingAndLoading(
            final ExpenseGroup group, final People people, final Categories categories)
            throws EranosException {
        section("12. Saving and loading");
        final String saved = group.save();
        System.out.print(
                """
                The group saves to %d bytes of JSON: its details and entries, never the totals.
                Ana's accounts are saved in clear text, as the library holds them:
                """
                        .formatted(saved.getBytes(StandardCharsets.UTF_8).length));

        for (final PaymentAccount account : group.member(people.ana()).orElseThrow().accounts()) {
            final String details =
                    switch (account.details()) {
                        case final PaymentAccountDetails.Iban iban -> iban.iban().toString();
                        case final PaymentAccountDetails.Username username ->
                                username.username().toString();
                    };
            check(saved.contains(details));

            System.out.println("  " + account.name() + ": " + details);
        }

        try (ExpenseGroup loaded = ExpenseGroup.load(saved)) {
            System.out.print(
                    """
                    Loading replays every entry through the same checks as adding it and rebuilds the
                    totals: the loaded group equals the saved one. Reading a SavedExpenseGroup and
                    loading it with into_expense_group reports a refusal as a typed error, not as text:
                    """);

            final List<Tampering> tampered =
                    List.of(
                            new Tampering(
                                    "\"format\": 5",
                                    replaceFirst(saved, "\"format\": 4", "\"format\": 5")),
                            new Tampering(
                                    "a blank group name",
                                    replaceFirst(
                                            saved,
                                            "\"name\": \"Lisbon and Porto\"",
                                            "\"name\": \" \"")),
                            new Tampering(
                                    "Lodging renamed FOOD",
                                    replaceFirst(
                                            saved, "\"name\": \"Lodging\"", "\"name\": \"FOOD\"")));
            final List<LoadRow> rows = new ArrayList<>();
            final List<Optional<ExpenseGroupFailure>> failures = new ArrayList<>();

            for (final Tampering tampering : tampered) {
                check(!saved.equals(tampering.text()));

                final Optional<EranosException> refused =
                        refusal(() -> ExpenseGroup.load(tampering.text()).close());
                check(refused.isPresent());

                rows.add(new LoadRow(tampering.change(), message(refused)));
                failures.add(groupFailure(refused));
            }

            printTable(LoadRow.HEADERS, rows, 2);

            check(saved.equals(loaded.save()));
            check(group.summary().equals(loaded.summary()));
            check(
                    List.of(
                                    Optional.of(new ExpenseGroupFailure.UnsupportedFormat(5)),
                                    Optional.of(new ExpenseGroupFailure.EmptyName()),
                                    Optional.of(
                                            new ExpenseGroupFailure.DuplicateCategoryName(
                                                    categories.food())))
                            .equals(failures));
        }
    }
}
