package eranos;

/** How a tip is shared among an expense's participants. */
public enum TipDistribution {
    /** In proportion to each participant's share of the amount. */
    Proportional,

    /** The same for every participant with a share of the amount above zero. */
    Equal;

    /**
     * The distribution the generated code holds as {@code distribution}.
     *
     * @param distribution the generated distribution
     * @return the distribution
     */
    static TipDistribution converted(final eranos.internal.TipDistribution distribution) {
        return switch (distribution) {
            case PROPORTIONAL -> Proportional;
            case EQUAL -> Equal;
        };
    }

    /**
     * The distribution as the generated code holds it.
     *
     * @return the generated distribution
     */
    eranos.internal.TipDistribution generated() {
        return switch (this) {
            case Proportional -> eranos.internal.TipDistribution.PROPORTIONAL;
            case Equal -> eranos.internal.TipDistribution.EQUAL;
        };
    }
}
