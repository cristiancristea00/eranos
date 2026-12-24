package eranos

import eranos.internal.moneyAdd
import eranos.internal.moneyFormat
import eranos.internal.moneyFromF64
import eranos.internal.moneyParse
import eranos.internal.moneySubtract

/**
 * An amount: a whole number of minor units of a currency, cents for the euro.
 *
 * An amount prints as the library writes it, "12.50 EUR", and adds and subtracts with its checks: both amounts in one
 * currency, and the result within range.
 */
public class Money(
    /** The amount in minor units: cents for the euro, none for the yen. */
    public val minorUnits: Long,
    /** The currency. */
    public val currency: CurrencyCode,
) {
    /** The amount as the generated code holds it, its currency as the numeric code. */
    internal val generated: eranos.internal.Money
        get() = eranos.internal.Money(minorUnits, currency.numericCode)

    /**
     * This amount plus [other].
     *
     * @throws EranosException.Money with [MoneyFailure.CurrencyMismatch] for amounts in two currencies, and
     *   [MoneyFailure.Overflow] for a sum out of range.
     */
    @Throws(EranosException::class)
    public operator fun plus(other: Money): Money =
        if (isCounted(other)) {
            Money(minorUnits + other.minorUnits, currency)
        } else {
            converting { moneyAdd(generated, other.generated).converted() }
        }

    /**
     * This amount minus [other].
     *
     * @throws EranosException.Money with [MoneyFailure.CurrencyMismatch] for amounts in two currencies, and
     *   [MoneyFailure.Overflow] for a difference out of range.
     */
    @Throws(EranosException::class)
    public operator fun minus(other: Money): Money =
        if (isCounted(other)) {
            Money(minorUnits - other.minorUnits, currency)
        } else {
            converting { moneySubtract(generated, other.generated).converted() }
        }

    /**
     * Whether the sum and the difference of this amount and [other] need no call.
     *
     * The library adds the minor units of two amounts in one currency, as the layer does, and refuses two currencies and a
     * result out of range. Two amounts within half the range have no such result, so only larger ones and two currencies go
     * to the library, which gives the error.
     */
    private fun isCounted(other: Money): Boolean = currency == other.currency && minorUnits in HALF_THE_RANGE && other.minorUnits in HALF_THE_RANGE

    /** Whether the amount is zero. */
    public val isZero: Boolean
        get() = 0L == minorUnits

    /** Whether the amount is above zero. */
    public val isPositive: Boolean
        get() = 0L < minorUnits

    /** Whether the amount is below zero. */
    public val isNegative: Boolean
        get() = 0L > minorUnits

    /** Whether [other] is of the same class, with the same [minorUnits] and [currency]. */
    override fun equals(other: Any?): Boolean = other is Money && minorUnits == other.minorUnits && currency == other.currency

    /** A hash of what [equals] compares. */
    override fun hashCode(): Int = hashOf(minorUnits, currency)

    /** The amount as the library writes it: "12.50 EUR". */
    override fun toString(): String = moneyFormat(generated)

    /** Zero, the parsing of an amount from its text, and its conversion from a double. */
    public companion object {
        /** Zero in [currency]. */
        public fun zero(currency: CurrencyCode): Money = Money(0, currency)

        /**
         * The amount written [text] in [currency]: "12.50", "12.5", or "-3".
         *
         * @throws EranosException.Money with [MoneyFailure.InvalidAmount] for text that is not a decimal number, and
         *   [MoneyFailure.TooManyDecimals] for more decimal places than the currency has.
         */
        @Throws(EranosException::class)
        public fun parse(
            text: String,
            currency: CurrencyCode,
        ): Money = converting { moneyParse(text, currency.numericCode).converted() }

        /**
         * The amount of the double [value] in [currency]: 1.005 in EUR is 1.01 EUR.
         *
         * The library writes the double in its shortest decimal form, rounds it half away from zero to the currency's
         * decimal places, and parses it, so every language gets the same amount from the same double.
         *
         * @throws EranosException.Money with [MoneyFailure.NotFinite] for NaN and the infinities, and [MoneyFailure.Overflow]
         *   for an amount that does not fit in 64-bit minor units.
         */
        @Throws(EranosException::class)
        public fun fromDouble(
            value: Double,
            currency: CurrencyCode,
        ): Money = converting { moneyFromF64(value, currency.numericCode).converted() }
    }
}

/** The minor units from -2⁶² to 2⁶² - 1, no two of which have a sum or a difference out of the range of a [Long]. */
private val HALF_THE_RANGE = (Long.MIN_VALUE / 2)..(Long.MAX_VALUE / 2)

/** The amount the generated code holds as [this]. */
internal fun eranos.internal.Money.converted(): Money = Money(minorUnits, CurrencyCode.numbered(currency))
