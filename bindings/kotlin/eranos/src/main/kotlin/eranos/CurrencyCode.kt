package eranos

import eranos.internal.CurrencyDetails
import eranos.internal.currencies
import eranos.internal.currencyParse

/**
 * A currency with minor units, as ISO 4217 lists it: the only currencies an amount can be in.
 *
 * A currency comes from the library's list, which the package reads once: look one up by its code with [of], or pick one
 * from [all]. The package holds one object per currency, which every amount in it shares.
 */
public class CurrencyCode internal constructor(
    /** The three-letter code: "EUR". */
    public val code: String,
    /** The English name: "Euro". */
    public val name: String,
    /** The three-digit numeric code: 978 for the euro. */
    public val numericCode: Int,
    /** How many decimal places its minor unit has: 2 for the euro, 0 for the yen. */
    public val decimalPlaces: Int,
) {
    /** Whether [other] is a currency with the same [numericCode], which no two currencies share. */
    override fun equals(other: Any?): Boolean = other is CurrencyCode && numericCode == other.numericCode

    /** A hash of what [equals] compares. */
    override fun hashCode(): Int = numericCode

    /** The code: "EUR". */
    override fun toString(): String = code

    /** The currencies of the library's list, and the lookup of one by its code. */
    public companion object {
        /** Every currency with minor units, by code. */
        public val all: List<CurrencyCode> by lazy { currencies().map { it.converted() } }

        /** The currency of each numeric code, at the code's index, so that an amount finds its currency without a hash. */
        private val byNumericCode: Array<CurrencyCode?> by lazy {
            arrayOfNulls<CurrencyCode>(NUMERIC_CODES).also { table -> all.forEach { table[it.numericCode] = it } }
        }

        /**
         * The currency with the ISO 4217 code [code].
         *
         * @throws EranosException.Money with [MoneyFailure.UnknownCurrency] for a code that names no currency with minor
         *   units.
         */
        @Throws(EranosException::class)
        public fun of(code: String): CurrencyCode = converting { numbered(currencyParse(code)) }

        /** The currency that crosses as [numericCode], the number of one of the library's. */
        internal fun numbered(numericCode: Int): CurrencyCode = checkNotNull(byNumericCode[numericCode])
    }
}

/** How many numeric codes ISO 4217 can give: each has three digits. */
private const val NUMERIC_CODES: Int = 1_000

/** The currency the library describes as [this]. */
private fun CurrencyDetails.converted(): CurrencyCode = CurrencyCode(code, name, numericCode, decimalPlaces.toInt())
