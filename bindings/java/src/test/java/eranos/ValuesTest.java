// The value types. Every text they show comes from the library, and every value an app builds is
// checked by the library's rules: a type that formatted on its own, kept derived text of its own,
// or let a refused value through would show an app another value than the library holds.

package eranos;

import static eranos.Flat.assertValue;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import eranos.internal.Eranos;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;

import java.util.List;
import java.util.Set;
import java.util.concurrent.Callable;

/**
 * The currencies, amounts, ratios, quantities, dates, times, contact details, and identifiers, and
 * the values an expense starts at.
 */
final class ValuesTest {
    /**
     * A text the identifier rules refuse, the failure that names why, and the library's message.
     */
    private record IdentifierRefusal(String text, IdFailure failure, String message) {}

    /**
     * A currency, an amount, or a check that read or wrote another way than the library's would
     * show an app another amount than the group holds.
     */
    @Test
    void currenciesAndAmountsReadAndWriteAsTheLibraryDoes() throws EranosException {
        final CurrencyCode euro = CurrencyCode.of("EUR");
        assertEquals("EUR", euro.code());
        assertEquals("Euro", euro.name());
        assertEquals("EUR", euro.toString());
        assertEquals(978, euro.numericCode());
        assertEquals(2, euro.decimalPlaces());
        assertTrue(CurrencyCode.all().contains(euro));

        final CurrencyCode lei = CurrencyCode.of("RON");
        assertValue(euro, CurrencyCode.of("EUR"), lei);

        final EranosException.Money unknown =
                assertThrows(EranosException.Money.class, () -> CurrencyCode.of("XYZ"));
        assertEquals(new MoneyFailure.UnknownCurrency(), unknown.failure());
        assertEquals("unknown currency code", unknown.getMessage());

        final Money price = Money.parse("12.5", euro);
        assertEquals(new Money(1_250, euro), price);
        assertEquals("12.50 EUR", price.toString());
        assertEquals(new Money(1_300, euro), price.plus(new Money(50, euro)));
        assertEquals(new Money(1_200, euro), price.minus(new Money(50, euro)));

        final Money zero = Money.zero(euro);
        assertEquals(new Money(0, euro), zero);
        assertEquals(
                List.of(true, false, false),
                List.of(zero.isZero(), zero.isPositive(), zero.isNegative()));
        assertEquals(
                List.of(false, true, false),
                List.of(price.isZero(), price.isPositive(), price.isNegative()));

        final Money refund = zero.minus(price);
        assertEquals(
                List.of(false, false, true),
                List.of(refund.isZero(), refund.isPositive(), refund.isNegative()));

        final EranosException.Money mismatch =
                assertThrows(EranosException.Money.class, () -> price.plus(new Money(1, lei)));
        assertEquals(new MoneyFailure.CurrencyMismatch(euro, lei), mismatch.failure());
        assertThrows(
                EranosException.Money.class,
                () -> new Money(Long.MAX_VALUE, euro).plus(new Money(1, euro)));
        assertThrows(
                EranosException.Money.class,
                () -> new Money(Long.MIN_VALUE, euro).minus(new Money(1, euro)));
        assertThrows(EranosException.Money.class, () -> Money.parse("twelve", euro));
    }

    /** Why an amount was refused, and the library's message. */
    private record Refusal(MoneyFailure failure, String message) {}

    /** What {@code compute} gives, or the refusal it throws. */
    private static Object outcome(final Callable<Money> compute) throws Exception {
        try {
            return compute.call();
        } catch (final EranosException.Money exception) {
            return new Refusal(exception.failure(), exception.getMessage());
        }
    }

    /**
     * A sum the layer worked out where the library refuses it would wrap an amount around, and one
     * it refused where the library gives it would lose an amount; the two agree on every pair of
     * amounts at the ends of the range, around half of it, and around zero.
     */
    @Test
    void amountsAddAndSubtractAsTheLibraryDoesUpToTheEndsOfTheRange() throws Exception {
        final CurrencyCode euro = CurrencyCode.of("EUR");
        final long[] ends = {
            Long.MIN_VALUE,
            Long.MIN_VALUE + 1,
            Long.MIN_VALUE / 2 - 1,
            Long.MIN_VALUE / 2,
            -1,
            0,
            1,
            Long.MAX_VALUE / 2,
            Long.MAX_VALUE / 2 + 1,
            Long.MAX_VALUE - 1,
            Long.MAX_VALUE
        };

        for (final long first : ends) {
            for (final long second : ends) {
                final Money left = new Money(first, euro);
                final Money right = new Money(second, euro);

                assertEquals(
                        outcome(() ->
                                Converting.call(() ->
                                        Money.converted(
                                                Eranos.moneyAdd(
                                                        left.generated(), right.generated())))),
                        outcome(() -> left.plus(right)));
                assertEquals(
                        outcome(() ->
                                Converting.call(() ->
                                        Money.converted(
                                                Eranos.moneySubtract(
                                                        left.generated(), right.generated())))),
                        outcome(() -> left.minus(right)));
            }
        }
    }

    /**
     * An amount crosses with its currency's numeric code alone, so a table that gave another
     * currency for a code would show every amount in the wrong one.
     */
    @Test
    void anAmountFindsItsCurrencyByTheNumericCode() throws EranosException {
        for (final CurrencyCode currency : CurrencyCode.all()) {
            final eranos.internal.Money generated = new Money(-5, currency).generated();

            assertEquals(currency.numericCode(), generated.currency());
            assertSame(currency, Money.converted(generated).currency());
            assertSame(currency, CurrencyCode.of(currency.code()));
        }

        assertEquals("Euro", CurrencyCode.of("EUR").name());
        assertEquals(978, CurrencyCode.of("EUR").numericCode());
    }

    /**
     * An amount written with other decimal places than its currency's would show an app another
     * amount than the group holds.
     */
    @Test
    void amountsWriteTheDecimalPlacesOfTheirCurrency() throws EranosException {
        final Money yen = new Money(1_234, CurrencyCode.of("JPY"));
        assertEquals(0, yen.currency().decimalPlaces());
        assertEquals("1234 JPY", yen.toString());
    }

    /**
     * A rate, a percentage, or a number of parts read or written another way than the library's
     * would divide an expense another way.
     */
    @Test
    void ratesPercentagesAndPartsReadAndWriteAsTheLibraryDoes() throws EranosException {
        final ExchangeRate rate = ExchangeRate.parse("4.970");
        assertEquals("4.97", rate.toString());
        assertValue(rate, ExchangeRate.parse("4.97"), ExchangeRate.parse("5"));

        final CurrencyCode lei = CurrencyCode.of("RON");
        final CurrencyCode euro = CurrencyCode.of("EUR");

        assertEquals(
                new Money(1, euro), ExchangeRate.parse("0.25").convert(new Money(2, lei), euro));
        assertThrows(EranosException.Money.class, () -> ExchangeRate.parse("0"));
        assertThrows(
                EranosException.Money.class,
                () -> ExchangeRate.parse("2").convert(new Money(Long.MAX_VALUE, lei), euro));

        final Percentage percentage = Percentage.parse("12.5 %");
        assertEquals(1_250, percentage.basisPoints());
        assertEquals("12.5%", percentage.toString());
        assertValue(percentage, Percentage.ofBasisPoints(1_250), Percentage.ofBasisPoints(1));

        final EranosException.Money negative =
                assertThrows(EranosException.Money.class, () -> Percentage.ofBasisPoints(-1));
        assertEquals(new MoneyFailure.InvalidPercentage(), negative.failure());
        assertThrows(EranosException.Money.class, () -> Percentage.parse("half"));

        final Parts parts = Parts.parse("0.5");
        assertEquals(50, parts.hundredths());
        assertEquals("0.5", parts.toString());
        assertValue(parts, Parts.ofHundredths(50), Parts.ofHundredths(1));

        final EranosException.Money none =
                assertThrows(EranosException.Money.class, () -> Parts.ofHundredths(0));
        assertEquals(new MoneyFailure.InvalidParts(), none.failure());
        assertThrows(EranosException.Money.class, () -> Parts.parse("half"));
    }

    /**
     * A quantity read, built, or written another way than the library's would divide another line
     * total, and one the library refuses, or one too large for a {@code long}, would reach an item.
     */
    @Test
    void quantitiesReadAndWriteAsTheLibraryDoes() throws EranosException {
        final Quantity weight = Quantity.parse("0.452");
        assertEquals(4_520, weight.tenThousandths());
        assertEquals("0.452", weight.toString());
        assertValue(weight, Quantity.ofTenThousandths(4_520), Quantity.ONE);
        assertEquals(Long.MAX_VALUE, Quantity.parse("922337203685477.5807").tenThousandths());
        assertEquals(10_000, Quantity.ONE.tenThousandths());
        assertEquals("1", Quantity.ONE.toString());

        final Quantity three = Quantity.ofWhole(3);
        assertEquals(30_000, three.tenThousandths());
        assertEquals("3", three.toString());
        assertEquals(
                9_223_372_036_854_770_000L,
                Quantity.ofWhole(922_337_203_685_477L).tenThousandths());

        final EranosException.Money zero =
                assertThrows(EranosException.Money.class, () -> Quantity.ofTenThousandths(0));
        assertEquals(new MoneyFailure.InvalidQuantity(), zero.failure());
        assertEquals(
                "invalid quantity: expected a positive number with at most 4 decimal places",
                zero.getMessage());
        assertEquals(
                new MoneyFailure.InvalidQuantity(),
                moneyFailure(() -> Quantity.parse("922337203685477.5808")));
        assertEquals(
                new MoneyFailure.InvalidQuantity(),
                moneyFailure(() -> Quantity.ofWhole(922_337_203_685_478L)));
    }

    /** The failure of the money module that {@code call} throws. */
    private static MoneyFailure moneyFailure(final Executable call) {
        return assertThrows(EranosException.Money.class, call).failure();
    }

    /**
     * An app that holds amounts as doubles would get other cents in Java than the library rounds
     * to, or an amount back from a value past the range.
     */
    @Test
    void amountsConvertFromDoublesAsTheLibraryConvertsThem() throws EranosException {
        final CurrencyCode euro = CurrencyCode.of("EUR");
        // The double nearest 1.005 lies just below it; its shortest form, 1.005, is what rounds.
        assertEquals(new Money(101, euro), Money.fromDouble(1.005, euro));
        assertEquals(new MoneyFailure.Overflow(), moneyFailure(() -> Money.fromDouble(1e21, euro)));
    }

    /**
     * A rate, a percentage, parts, or a quantity held as a double would become other digits in Java
     * than in the library, or a number too large for the layer's integers would wrap.
     */
    @Test
    void ratesRatiosAndQuantitiesConvertFromDoublesAsTheLibraryConvertsThem()
            throws EranosException {
        assertEquals("0.30000000000000004", ExchangeRate.fromDouble(0.1 + 0.2).toString());
        assertEquals(
                new MoneyFailure.InvalidExchangeRate(),
                moneyFailure(() -> ExchangeRate.fromDouble(0.0)));

        assertEquals(1_235, Percentage.fromDouble(12.345).basisPoints());
        // Above 21 474 836.47 %, the basis points do not fit an int.
        assertEquals(
                new MoneyFailure.InvalidPercentage(),
                moneyFailure(() -> Percentage.fromDouble(30_000_000.0)));

        assertEquals(101, Parts.fromDouble(1.005).hundredths());
        assertEquals(
                new MoneyFailure.InvalidParts(),
                moneyFailure(() -> Parts.fromDouble(30_000_000.0)));

        assertEquals(4_521, Quantity.fromDouble(0.45205).tenThousandths());
        // Above 922 337 203 685 477.5807, the ten-thousandths do not fit a long.
        assertEquals(
                new MoneyFailure.InvalidQuantity(), moneyFailure(() -> Quantity.fromDouble(1e21)));
    }

    /**
     * A date or a time read or written another way than the library's, or one that does not exist,
     * would put an entry on another day.
     */
    @Test
    void datesAndTimesReadAndWriteAsTheLibraryDoes() throws EranosException {
        final CalendarDate date = CalendarDate.of(2026, 9, 23);
        assertEquals("2026-09-23", date.toString());
        assertEquals(2026, date.year());
        assertEquals(9, date.month());
        assertEquals(23, date.day());
        assertValue(
                date,
                CalendarDate.parse("2026-09-23"),
                CalendarDate.of(2027, 9, 23),
                CalendarDate.of(2026, 10, 23),
                CalendarDate.of(2026, 9, 24));

        final EranosException.Calendar invalid =
                assertThrows(EranosException.Calendar.class, () -> CalendarDate.of(2026, 2, 30));
        assertEquals(new CalendarFailure.InvalidDate(), invalid.failure());
        assertEquals(
                "invalid date: expected an existing ISO 8601 date between years 1 and 9999",
                invalid.getMessage());
        assertThrows(EranosException.Calendar.class, () -> CalendarDate.parse("2026-02-30"));

        final TimeOfDay time = TimeOfDay.of(18, 30);
        assertEquals("18:30", time.toString());
        assertEquals(18, time.hour());
        assertEquals(30, time.minute());
        assertValue(time, TimeOfDay.parse("18:30"), TimeOfDay.of(19, 30), TimeOfDay.of(18, 31));
        assertEquals(
                new CalendarFailure.InvalidTime(),
                assertThrows(EranosException.Calendar.class, () -> TimeOfDay.of(24, 0)).failure());
        assertThrows(EranosException.Calendar.class, () -> TimeOfDay.parse("25:00"));
    }

    /**
     * Contact and account details kept in another form than the library's, or refused ones let
     * through, would reach the group unchecked.
     */
    @Test
    void contactAndAccountDetailsReadAsTheLibraryDoes() throws EranosException {
        final Email email = Email.parse(" ana@example.com ");
        assertEquals("ana@example.com", email.toString());
        assertValue(email, Email.parse("ana@example.com"), Email.parse("bob@example.com"));
        assertThrows(EranosException.Contact.class, () -> Email.parse("ana"));

        final PhoneNumber phone = PhoneNumber.parse("+40 712 345 678");
        assertEquals("+40712345678", phone.e164());
        assertEquals("+40 712 345 678", phone.international());
        assertEquals("+40 712 345 678", phone.toString());
        assertValue(
                phone,
                PhoneNumber.parse("+40712345678"),
                PhoneNumber.converted(
                        new eranos.internal.PhoneNumber("+40712345679", phone.international())),
                PhoneNumber.converted(
                        new eranos.internal.PhoneNumber(phone.e164(), "+40 712 345 679")));
        assertThrows(EranosException.Contact.class, () -> PhoneNumber.parse("0712345678"));

        final Iban iban = Iban.parse("ro49 aaaa 1b31 0075 9384 0000");
        assertEquals("RO49AAAA1B31007593840000", iban.toString());
        assertEquals("RO", iban.countryCode());
        assertValue(
                iban,
                Iban.parse("RO49AAAA1B31007593840000"),
                Iban.known("GB82WEST12345698765432", iban.countryCode()),
                Iban.known(iban.toString(), "GB"));

        final EranosException.PaymentAccount refused =
                assertThrows(
                        EranosException.PaymentAccount.class,
                        () -> Iban.parse("RO49AAAA1B31007593840001"));
        assertEquals(
                new PaymentAccountFailure.InvalidIban(new IbanReason.InvalidChecksum()),
                refused.failure());
        assertEquals("invalid IBAN: the check digits do not match", refused.getMessage());

        final Username username = Username.parse(" ana.pays ");
        assertEquals("ana.pays", username.toString());
        assertValue(username, Username.parse("ana.pays"), Username.parse("bob.pays"));
        assertThrows(EranosException.PaymentAccount.class, () -> Username.parse(" "));

        final Language language = Language.parse("pt-pt");
        assertEquals("pt-PT", language.toString());
        assertValue(language, Language.parse("pt-PT"), Language.parse("ro-RO"));

        final EranosException.Language tag =
                assertThrows(EranosException.Language.class, () -> Language.parse("not a tag"));
        assertEquals(new LanguageFailure.InvalidLanguage(), tag.failure());
        assertEquals(
                "invalid language tag: expected a BCP 47 tag such as `en` or `ro-RO`",
                tag.getMessage());
    }

    /**
     * Identifiers of different entities that compared, or printed, as each other's text would let
     * an app store one and read back another.
     */
    @Test
    void anIdentifierIsItsText() {
        final String text = "0192f1c3-0000-7000-8000-000000000001";
        assertEquals(text, new ExpenseGroupId(text).value());
        assertEquals(text, new ExpenseGroupId(text).toString());
        assertEquals(text, new MemberId(text).toString());
        assertEquals(text, new CategoryId(text).toString());
        assertEquals(text, new ExpenseId(text).toString());
        assertEquals(text, new TransferId(text).toString());
        assertThrows(NullPointerException.class, () -> new MemberId(null));
    }

    /**
     * A generated identifier that the rules refuse would fail the call that carries it, and two
     * generated one after the other that were equal, of one kind or of two, would merge two
     * entries; one out of order would list a new entry before an older one.
     */
    @Test
    void generatedIdentifiersFollowTheRulesAndCountUp() throws EranosException {
        final ExpenseGroupId group = ExpenseGroupId.generate();
        final MemberId member = MemberId.generate();
        final CategoryId category = CategoryId.generate();
        final ExpenseId expense = ExpenseId.generate();
        final TransferId transfer = TransferId.generate();

        assertEquals(group, ExpenseGroupId.parse(group.value()));
        assertEquals(member, MemberId.parse(member.value()));
        assertEquals(category, CategoryId.parse(category.value()));
        assertEquals(expense, ExpenseId.parse(expense.value()));
        assertEquals(transfer, TransferId.parse(transfer.value()));

        final List<String> texts =
                List.of(
                        group.value(),
                        member.value(),
                        category.value(),
                        expense.value(),
                        transfer.value());
        assertEquals(texts.size(), Set.copyOf(texts).size());
        assertEquals(texts.stream().sorted().toList(), texts);
    }

    /**
     * An identifier that parsing let through against the library's rules would be refused only when
     * a call carries it, after the app stored it; one parsed into another text, or refused for
     * another rule, would show an app another identifier or another reason.
     */
    @Test
    void identifiersParseAsTheLibraryReadsThem() throws EranosException {
        // Kept as it is, case and inner spaces included; the limit is 64 bytes of UTF-8, which 32
        // two-byte characters reach.
        for (final String text : List.of("-food", "!a", "Lisboa · 2026", "é".repeat(32))) {
            assertEquals(new ExpenseGroupId(text), ExpenseGroupId.parse(text));
            assertEquals(new MemberId(text), MemberId.parse(text));
            assertEquals(new CategoryId(text), CategoryId.parse(text));
            assertEquals(new ExpenseId(text), ExpenseId.parse(text));
            assertEquals(new TransferId(text), TransferId.parse(text));
        }

        // Each refusal names the first rule the text breaks.
        for (final IdentifierRefusal refusal :
                List.of(
                        new IdentifierRefusal(
                                "", new IdFailure.Empty(), "an identifier must not be empty"),
                        new IdentifierRefusal(
                                "é".repeat(33),
                                new IdFailure.TooLong(),
                                "an identifier can be at most 64 bytes long"),
                        new IdentifierRefusal(
                                "a\tb",
                                new IdFailure.ControlCharacter(),
                                "an identifier cannot contain control characters"),
                        new IdentifierRefusal(
                                " x",
                                new IdFailure.SurroundingWhitespace(),
                                "an identifier cannot start or end with whitespace"))) {
            final EranosException.Id refused =
                    assertThrows(EranosException.Id.class, () -> MemberId.parse(refusal.text()));
            assertEquals(refusal.failure(), refused.failure());
            assertEquals(refusal.message(), refused.getMessage());
        }
    }

    /**
     * A built-in category's identifier or a no-tip rule other than the library's would put an
     * expense the app left in the built-in category into another one, or give an expense the app
     * left without a tip a tip, or one shared another way than the library's own expense without a
     * tip.
     */
    @Test
    void theBuiltInCategoryAndTheNoTipRuleAreTheLibrarys() throws EranosException {
        assertEquals("00000000-0000-0000-0000-000000000000", CategoryId.UNCATEGORISED.value());
        assertEquals(
                new CategoryId(eranos.internal.Eranos.categoryIdUncategorised()),
                CategoryId.UNCATEGORISED);
        assertEquals(CategoryId.UNCATEGORISED, CategoryId.parse(CategoryId.UNCATEGORISED.value()));
        assertEquals(
                new TipRule(
                        new TipValue.Percentage(Percentage.ofBasisPoints(0)),
                        TipDistribution.Proportional),
                TipRule.NONE);
        assertEquals(TipRule.converted(eranos.internal.Eranos.tipRuleNone()), TipRule.NONE);
    }

    /**
     * A phone number or an IBAN that asked the library for its derived text on every read could
     * fail to show a value it holds, and one that derived the text itself could show another form
     * of the number or another country than the library's; both read it from the record the library
     * sent, which crosses back whole.
     */
    @Test
    void aPhoneNumberAndAnIbanReadTheirDerivedTextFromTheirRecord() {
        final eranos.internal.PhoneNumber sent =
                new eranos.internal.PhoneNumber("+40712345678", "as the record holds it");
        final PhoneNumber phone = PhoneNumber.converted(sent);

        assertEquals("+40712345678", phone.e164());
        assertEquals("as the record holds it", phone.international());
        assertEquals("as the record holds it", phone.toString());
        assertEquals(sent, phone.generated());
        assertNotEquals(
                phone,
                PhoneNumber.converted(
                        new eranos.internal.PhoneNumber("+40712345678", "+40 712 345 678")));

        final Iban iban = Iban.known("RO49AAAA1B31007593840000", "as the record holds it");
        assertEquals("RO49AAAA1B31007593840000", iban.toString());
        assertEquals("as the record holds it", iban.countryCode());
        assertEquals(
                new eranos.internal.PaymentAccountDetails.Iban(
                        "RO49AAAA1B31007593840000", "as the record holds it"),
                Conversions.generated(new PaymentAccountDetails.Iban(iban)));
        assertNotEquals(iban, Iban.known("RO49AAAA1B31007593840000", "RO"));
    }

    /**
     * A phone number whose international form, or an IBAN whose country code, is not the one the
     * library derives would reach the group as a value the library never wrote. The layer's public
     * types build no such value: only the records the library sends do.
     */
    @Test
    void aPhoneNumberOrAnIbanWhoseDerivedTextIsNotTheLibrarysIsRefused() throws EranosException {
        final Flat flat = new Flat();
        final Member grouped =
                Member.builder("Carol")
                        .phone(
                                PhoneNumber.converted(
                                        new eranos.internal.PhoneNumber(
                                                "+40712345678", "+40 7123 45678")))
                        .build();
        final EranosException.MismatchedRecord phone =
                assertThrows(
                        EranosException.MismatchedRecord.class,
                        () -> flat.group.addMember(grouped));

        assertEquals(MismatchedField.PhoneInternational, phone.field());

        final Member banked =
                Member.builder("Dan")
                        .accounts(
                                List.of(
                                        new PaymentAccount(
                                                "Bank",
                                                new PaymentAccountDetails.Iban(
                                                        Iban.known(
                                                                "RO49AAAA1B31007593840000",
                                                                "GB")))))
                        .build();
        final EranosException.MismatchedRecord iban =
                assertThrows(
                        EranosException.MismatchedRecord.class, () -> flat.group.addMember(banked));

        assertEquals(MismatchedField.IbanCountryCode, iban.field());
        assertEquals(
                List.of(flat.ana, flat.bob),
                flat.group.members().stream().map(Member::id).toList());
    }
}
