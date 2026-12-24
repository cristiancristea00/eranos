package eranos;

/** What a discount is taken off. */
public enum DiscountScope {
    /** The line total, the unit price times the quantity: one discount for the whole line. */
    Line,

    /** The price of each unit, before it is multiplied by the quantity. */
    Unit;

    /**
     * The scope the generated code holds as {@code scope}.
     *
     * @param scope the generated scope
     * @return the scope
     */
    static DiscountScope converted(final eranos.internal.DiscountScope scope) {
        return switch (scope) {
            case LINE -> Line;
            case UNIT -> Unit;
        };
    }

    /**
     * The scope as the generated code holds it.
     *
     * @return the generated scope
     */
    eranos.internal.DiscountScope generated() {
        return switch (this) {
            case Line -> eranos.internal.DiscountScope.LINE;
            case Unit -> eranos.internal.DiscountScope.UNIT;
        };
    }
}
