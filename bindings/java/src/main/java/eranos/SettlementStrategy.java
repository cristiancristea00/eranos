package eranos;

/** How balances turn into payments. */
public enum SettlementStrategy {
    /**
     * The fewest payments while at most 20 balances are left after exact opposites pay each other,
     * the greedy plan beyond; the settlement names the strategy whose plan it is.
     */
    Adaptive,

    /** The fewest payments possible. */
    MinimumTransfers,

    /**
     * The largest debtor pays the largest creditor, repeatedly, after exact opposites pay each
     * other where that saves a payment.
     */
    Greedy,

    /** Everyone pays back the people who paid for them. */
    Direct;

    /**
     * The strategy the generated code holds as {@code strategy}.
     *
     * @param strategy the generated strategy
     * @return the strategy
     */
    static SettlementStrategy converted(final eranos.internal.SettlementStrategy strategy) {
        return switch (strategy) {
            case ADAPTIVE -> Adaptive;
            case MINIMUM_TRANSFERS -> MinimumTransfers;
            case GREEDY -> Greedy;
            case DIRECT -> Direct;
        };
    }

    /**
     * The strategy as the generated code holds it.
     *
     * @return the generated strategy
     */
    eranos.internal.SettlementStrategy generated() {
        return switch (this) {
            case Adaptive -> eranos.internal.SettlementStrategy.ADAPTIVE;
            case MinimumTransfers -> eranos.internal.SettlementStrategy.MINIMUM_TRANSFERS;
            case Greedy -> eranos.internal.SettlementStrategy.GREEDY;
            case Direct -> eranos.internal.SettlementStrategy.DIRECT;
        };
    }
}
