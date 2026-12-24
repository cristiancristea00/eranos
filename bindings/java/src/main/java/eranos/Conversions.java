package eranos;

import eranos.internal.Eranos;

/**
 * The conversions of the sealed interfaces between this package and the generated code, which an
 * interface cannot hold as package-private methods of its own. Every switch is exhaustive, so a new
 * variant on either side fails the build.
 */
final class Conversions {
    private Conversions() {}

    /**
     * The details the generated code holds as {@code details}.
     *
     * @param details the generated details
     * @return the details
     */
    static PaymentAccountDetails converted(final eranos.internal.PaymentAccountDetails details) {
        return switch (details) {
            case final eranos.internal.PaymentAccountDetails.Iban iban ->
                    new PaymentAccountDetails.Iban(Iban.known(iban.iban(), iban.countryCode()));
            case final eranos.internal.PaymentAccountDetails.Username username ->
                    new PaymentAccountDetails.Username(Username.known(username.username()));
        };
    }

    /**
     * The details as the generated code holds them.
     *
     * @param details the details
     * @return the generated details
     */
    static eranos.internal.PaymentAccountDetails generated(final PaymentAccountDetails details) {
        return switch (details) {
            case final PaymentAccountDetails.Iban iban ->
                    new eranos.internal.PaymentAccountDetails.Iban(
                            iban.iban().toString(), iban.iban().countryCode());
            case final PaymentAccountDetails.Username username ->
                    new eranos.internal.PaymentAccountDetails.Username(
                            username.username().toString());
        };
    }

    /**
     * The balance the generated code holds as {@code balance}.
     *
     * @param balance the generated balance
     * @return the balance
     */
    static Balance converted(final eranos.internal.Balance balance) {
        return switch (balance) {
            case final eranos.internal.Balance.Owes owes ->
                    new Balance.Owes(Money.converted(owes.amount()));
            case eranos.internal.Balance.Settled _ -> new Balance.Settled();
            case final eranos.internal.Balance.GetsBack getsBack ->
                    new Balance.GetsBack(Money.converted(getsBack.amount()));
        };
    }

    /**
     * The balance as the generated code holds it.
     *
     * @param balance the balance
     * @return the generated balance
     */
    static eranos.internal.Balance generated(final Balance balance) {
        return switch (balance) {
            case final Balance.Owes owes ->
                    new eranos.internal.Balance.Owes(owes.amount().generated());
            case Balance.Settled _ -> new eranos.internal.Balance.Settled();
            case final Balance.GetsBack getsBack ->
                    new eranos.internal.Balance.GetsBack(getsBack.amount().generated());
        };
    }

    /**
     * The balance as the library writes it.
     *
     * @param balance the balance
     * @return the text: "owes 12.00 EUR"
     */
    static String formatted(final Balance balance) {
        return Eranos.balanceFormat(generated(balance));
    }

    /**
     * The cost the generated code holds as {@code cost}.
     *
     * @param cost the generated cost
     * @return the cost
     */
    static Cost converted(final eranos.internal.Cost cost) {
        return switch (cost) {
            case final eranos.internal.Cost.Local local ->
                    new Cost.Local(Money.converted(local.amount()));
            case final eranos.internal.Cost.Converted converted ->
                    new Cost.Converted(
                            Money.converted(converted.amount()),
                            ExchangeRate.known(converted.rate()));
        };
    }

    /**
     * The cost as the generated code holds it.
     *
     * @param cost the cost
     * @return the generated cost
     */
    static eranos.internal.Cost generated(final Cost cost) {
        return switch (cost) {
            case final Cost.Local local ->
                    new eranos.internal.Cost.Local(local.amount().generated());
            case final Cost.Converted converted ->
                    new eranos.internal.Cost.Converted(
                            converted.amount().generated(), converted.rate().toString());
        };
    }

    /**
     * The expense split the generated code holds as {@code split}.
     *
     * @param split the generated split
     * @return the split
     */
    static ExpenseSplit converted(final eranos.internal.ExpenseSplit split) {
        return switch (split) {
            case final eranos.internal.ExpenseSplit.Whole whole ->
                    new ExpenseSplit.Whole(converted(whole.split()));
            case final eranos.internal.ExpenseSplit.Itemised itemised ->
                    new ExpenseSplit.Itemised(
                            itemised.items().stream().map(ExpenseItem::converted).toList());
        };
    }

    /**
     * The expense split as the generated code holds it.
     *
     * @param split the split
     * @return the generated split
     */
    static eranos.internal.ExpenseSplit generated(final ExpenseSplit split) {
        return switch (split) {
            case final ExpenseSplit.Whole whole ->
                    new eranos.internal.ExpenseSplit.Whole(generated(whole.split()));
            case final ExpenseSplit.Itemised itemised ->
                    new eranos.internal.ExpenseSplit.Itemised(
                            itemised.items().stream().map(ExpenseItem::generated).toList());
        };
    }

    /**
     * The split the generated code holds as {@code split}.
     *
     * @param split the generated split
     * @return the split
     */
    static Split converted(final eranos.internal.Split split) {
        return switch (split) {
            case final eranos.internal.Split.Equal equal ->
                    new Split.Equal(equal.members().stream().map(MemberId::new).toList());
            case final eranos.internal.Split.Parts parts ->
                    new Split.Parts(parts.shares().stream().map(MemberParts::converted).toList());
            case final eranos.internal.Split.Percentages percentages ->
                    new Split.Percentages(
                            percentages.shares().stream()
                                    .map(MemberPercentage::converted)
                                    .toList());
            case final eranos.internal.Split.Amounts amounts ->
                    new Split.Amounts(
                            amounts.shares().stream().map(MemberAmount::converted).toList());
        };
    }

    /**
     * The split as the generated code holds it.
     *
     * @param split the split
     * @return the generated split
     */
    static eranos.internal.Split generated(final Split split) {
        return switch (split) {
            case final Split.Equal equal ->
                    new eranos.internal.Split.Equal(
                            equal.members().stream().map(MemberId::value).toList());
            case final Split.Parts parts ->
                    new eranos.internal.Split.Parts(
                            parts.shares().stream().map(MemberParts::generated).toList());
            case final Split.Percentages percentages ->
                    new eranos.internal.Split.Percentages(
                            percentages.shares().stream()
                                    .map(MemberPercentage::generated)
                                    .toList());
            case final Split.Amounts amounts ->
                    new eranos.internal.Split.Amounts(
                            amounts.shares().stream().map(MemberAmount::generated).toList());
        };
    }

    /**
     * The discount's value the generated code holds as {@code value}.
     *
     * @param value the generated value
     * @return the value
     */
    static DiscountValue converted(final eranos.internal.DiscountValue value) {
        return switch (value) {
            case final eranos.internal.DiscountValue.Percentage percentage ->
                    new DiscountValue.Percentage(Percentage.known(percentage.basisPoints()));
            case final eranos.internal.DiscountValue.Fixed fixed ->
                    new DiscountValue.Fixed(Money.converted(fixed.amount()));
        };
    }

    /**
     * The discount's value as the generated code holds it.
     *
     * @param value the value
     * @return the generated value
     */
    static eranos.internal.DiscountValue generated(final DiscountValue value) {
        return switch (value) {
            case final DiscountValue.Percentage percentage ->
                    new eranos.internal.DiscountValue.Percentage(
                            percentage.percentage().basisPoints());
            case final DiscountValue.Fixed fixed ->
                    new eranos.internal.DiscountValue.Fixed(fixed.amount().generated());
        };
    }

    /**
     * The tip's value the generated code holds as {@code value}.
     *
     * @param value the generated value
     * @return the value
     */
    static TipValue converted(final eranos.internal.TipValue value) {
        return switch (value) {
            case final eranos.internal.TipValue.Percentage percentage ->
                    new TipValue.Percentage(Percentage.known(percentage.basisPoints()));
            case final eranos.internal.TipValue.Fixed fixed ->
                    new TipValue.Fixed(Money.converted(fixed.amount()));
        };
    }

    /**
     * The tip's value as the generated code holds it.
     *
     * @param value the value
     * @return the generated value
     */
    static eranos.internal.TipValue generated(final TipValue value) {
        return switch (value) {
            case final TipValue.Percentage percentage ->
                    new eranos.internal.TipValue.Percentage(percentage.percentage().basisPoints());
            case final TipValue.Fixed fixed ->
                    new eranos.internal.TipValue.Fixed(fixed.amount().generated());
        };
    }
}
