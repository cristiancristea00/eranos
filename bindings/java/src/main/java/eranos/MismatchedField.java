package eranos;

/**
 * The field of a record that the library derives from the record's other fields, and which a record
 * gave another way: what {@link EranosException.MismatchedRecord} names.
 */
public enum MismatchedField {
    /** The country code of an IBAN, which the library derives from the IBAN. */
    IbanCountryCode,

    /** The international form of a phone number, which the library writes from its E.164 form. */
    PhoneInternational,

    /**
     * The name, numeric code, or decimal places of a currency, which the library holds for its
     * code; a code in lower case names no currency the library lists either.
     */
    CurrencyDetails;

    /**
     * The field the generated code holds as {@code field}.
     *
     * @param field the generated field
     * @return the field
     */
    static MismatchedField converted(final eranos.internal.MismatchedField field) {
        return switch (field) {
            case IBAN_COUNTRY_CODE -> IbanCountryCode;
            case PHONE_INTERNATIONAL -> PhoneInternational;
            case CURRENCY_DETAILS -> CurrencyDetails;
        };
    }
}
