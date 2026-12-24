package eranos;

import eranos.internal.CurrencyDetails;
import eranos.internal.Eranos;

import java.util.List;
import java.util.Objects;

/**
 * A currency with minor units, as ISO 4217 lists it: the only currencies an amount can be in.
 *
 * <p>A currency comes from the library: look one up by its code with {@link #of}, or pick one from
 * {@link #all}. The package reads the library's list once and holds one object per currency, which
 * every amount in it shares.
 */
public final class CurrencyCode {
    private final String code;
    private final String name;
    private final int numericCode;
    private final int decimalPlaces;

    private CurrencyCode(
            final String code, final String name, final int numericCode, final int decimalPlaces) {
        this.code = code;
        this.name = name;
        this.numericCode = numericCode;
        this.decimalPlaces = decimalPlaces;
    }

    /** The library's list of currencies, read on first use. */
    private static final class Listed {
        private Listed() {}

        /** Every currency with minor units, by code. */
        static final List<CurrencyCode> ALL =
                Eranos.currencies().stream().map(CurrencyCode::described).toList();

        /**
         * The currency of each numeric code, at the code's index, so that an amount finds its
         * currency without a hash.
         */
        static final CurrencyCode[] BY_NUMERIC_CODE = byNumericCode();

        private static CurrencyCode[] byNumericCode() {
            final int last = ALL.stream().mapToInt(CurrencyCode::numericCode).max().orElseThrow();
            final CurrencyCode[] table = new CurrencyCode[last + 1];

            for (final CurrencyCode currency : ALL) {
                table[currency.numericCode] = currency;
            }

            return table;
        }
    }

    /**
     * Every currency with minor units, by code.
     *
     * @return the currencies
     */
    public static List<CurrencyCode> all() {
        return Listed.ALL;
    }

    /**
     * The currency with the ISO 4217 code {@code code}.
     *
     * @param code the three-letter code: "EUR"
     * @return the currency
     * @throws EranosException.Money with {@link MoneyFailure.UnknownCurrency} for a code that names
     *     no currency with minor units
     */
    public static CurrencyCode of(final String code) throws EranosException {
        return Converting.call(() -> converted(Eranos.currencyParse(code)));
    }

    /**
     * The currency that crosses as {@code numericCode}.
     *
     * @param numericCode the numeric code of one of the library's currencies
     * @return the currency
     */
    static CurrencyCode converted(final int numericCode) {
        return Objects.requireNonNull(Listed.BY_NUMERIC_CODE[numericCode]);
    }

    /**
     * The currency the library describes as {@code details}.
     *
     * <p>The decimal places cross as a {@code byte}, which holds the library's unsigned 8-bit
     * number, so they are read unsigned.
     *
     * @param details the description
     * @return the currency
     */
    private static CurrencyCode described(final CurrencyDetails details) {
        return new CurrencyCode(
                details.code(),
                details.name(),
                details.numericCode(),
                Byte.toUnsignedInt(details.decimalPlaces()));
    }

    /**
     * The three-letter code.
     *
     * @return the code: "EUR"
     */
    public String code() {
        return code;
    }

    /**
     * The English name.
     *
     * @return the name: "Euro"
     */
    public String name() {
        return name;
    }

    /**
     * The three-digit numeric code.
     *
     * @return 978 for the euro
     */
    public int numericCode() {
        return numericCode;
    }

    /**
     * How many decimal places its minor unit has.
     *
     * @return 2 for the euro, 0 for the yen
     */
    public int decimalPlaces() {
        return decimalPlaces;
    }

    @Override
    public boolean equals(final Object other) {
        return other instanceof final CurrencyCode currency && numericCode == currency.numericCode;
    }

    @Override
    public int hashCode() {
        return numericCode;
    }

    /**
     * The code.
     *
     * @return the code: "EUR"
     */
    @Override
    public String toString() {
        return code;
    }
}
