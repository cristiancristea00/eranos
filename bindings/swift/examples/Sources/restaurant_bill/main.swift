// An itemised restaurant bill: every line is split among the people who had it, quantities multiply the unit price, and
// the tip is shared either in proportion to what each person ordered or equally; then a line weighed on a scale, and
// discounts off the line and off each unit. The port of the Rust example `restaurant_bill`, which prints the same report.

private import Eranos
private import Report

private struct LineRow: TableRow {
    fileprivate static let headers = ["Item", "Shared by", "Quantity", "Unit price", "Line total"]

    fileprivate let name: String
    fileprivate let participants: String
    fileprivate let quantity: Quantity
    fileprivate let unitPrice: Money
    fileprivate let lineTotal: Money

    fileprivate var cells: [String] {
        [self.name, self.participants, "\(self.quantity)", "\(self.unitPrice)", "\(self.lineTotal)"]
    }
}

private struct DiscountRow: TableRow {
    fileprivate static let headers = ["Item", "Quantity", "Unit price", "Before discount", "Discount", "Line total"]

    fileprivate let name: String
    fileprivate let quantity: Quantity
    fileprivate let unitPrice: Money
    fileprivate let lineTotalBeforeDiscount: Money
    fileprivate let discountAmount: Money
    fileprivate let lineTotal: Money

    fileprivate var cells: [String] {
        [self.name, "\(self.quantity)", "\(self.unitPrice)", "\(self.lineTotalBeforeDiscount)", "\(self.discountAmount)", "\(self.lineTotal)"]
    }
}

private struct TipRow: TableRow {
    fileprivate static let headers = ["Member", "Ordered", "Tip by consumption", "Pays", "Tip shared equally", "Pays"]

    fileprivate let name: String
    fileprivate let subtotal: Money
    fileprivate let proportionalTip: Money
    fileprivate let proportionalTotal: Money
    fileprivate let equalTip: Money
    fileprivate let equalTotal: Money

    fileprivate var cells: [String] {
        [self.name, "\(self.subtotal)", "\(self.proportionalTip)", "\(self.proportionalTotal)", "\(self.equalTip)", "\(self.equalTotal)"]
    }
}

private let euro: CurrencyCode = try .init(code: "EUR")

/// The amount written `text`, in euros.
private func eur(_ text: String) throws(EranosError) -> Money {
    try .init(parsing: text, in: euro)
}

/// Stops the example unless `found` is the amount written `expected`, in euros.
private func expect(_ expected: String, _ found: Money?) throws(EranosError) {
    let amount = try eur(expected)
    precondition(amount == found)
}

/// The receipt: every line with the members who had it.
private func receipt(_ ana: Member.ID, _ bob: Member.ID, _ carol: Member.ID) throws(EranosError) -> [ExpenseItem] {
    [
        .init(name: "Ciorbă", unitPrice: try eur("8.00"), split: .equal([ana])),
        .init(name: "Sarmale", unitPrice: try eur("14.00"), split: .equal([bob, carol]), quantity: try .init(whole: 2)),
        .init(
            name: "Papanași",
            unitPrice: try eur("9.00"),
            split: .parts([.init(member: ana, parts: try .init(hundredths: 100)), .init(member: carol, parts: try .init(hundredths: 200))])
        ),
        .init(name: "Lemonade", unitPrice: try eur("3.00"), split: .equal([ana, bob, carol]), quantity: try .init(whole: 3))
    ]
}

/// A second round: telemea weighed on a scale with 10 % off the line, three lemonades with 1.00 off each, and papanași
/// on the house.
private struct SecondRound {
    fileprivate let telemea: ExpenseItem
    fileprivate let lemonade: ExpenseItem
    fileprivate let papanasi: ExpenseItem

    /// The round's lines, in the order of the receipt.
    fileprivate var items: [ExpenseItem] {
        [self.telemea, self.lemonade, self.papanasi]
    }
}

/// The second round's lines, with the members who had them.
private func secondRound(_ ana: Member.ID, _ bob: Member.ID, _ carol: Member.ID) throws(EranosError) -> SecondRound {
    // The scale reports the weight as a double.
    let weight: Quantity = try .init(0.35)

    return .init(
        telemea: .init(
            name: "Telemea",
            unitPrice: try eur("42.00"),
            split: .equal([ana, bob]),
            quantity: weight,
            discount: .init(value: .percentage(try .init(parsing: "10")))
        ),
        lemonade: .init(
            name: "Lemonade",
            unitPrice: try eur("3.00"),
            split: .equal([ana, bob, carol]),
            quantity: try .init(whole: 3),
            discount: .init(value: .fixed(try eur("1.00")), scope: .unit)
        ),
        papanasi: .init(
            name: "Papanași",
            unitPrice: try eur("9.00"),
            split: .equal([carol]),
            discount: .init(value: .percentage(try .init(parsing: "100")))
        )
    )
}

/// How `expense` would divide if it were added to `group`, computed on a copy loaded from the group's saved form, so
/// the group itself is unchanged.
private func preview(_ group: ExpenseGroup, _ expense: Expense) throws(EranosError) -> ExpenseShares? {
    let copy: ExpenseGroup = try .load(group.save())

    return try copy.shares(of: try copy.add(expense))
}

/// What `member` consumed of the expense that `shares` divides.
private func consumed(_ shares: ExpenseShares?, _ member: Member.ID) -> Money? {
    shares?.members.first { share in share.member == member }?.share
}

/// Section 4: the second round's lines, each with its total before the discount, the discount, and its line total, and a
/// discount refused for being larger than its line.
private func weighedLinesAndDiscounts(_ ana: Member.ID, _ bob: Member.ID, _ carol: Member.ID) throws(EranosError) {
    section("4. Weighed lines and discounts")
    let round = try secondRound(ana, bob, carol)
    printTable(
        try round.items.map { item throws(EranosError) in
            DiscountRow(
                name: item.name,
                quantity: item.quantity,
                unitPrice: item.unitPrice,
                lineTotalBeforeDiscount: try item.lineTotalBeforeDiscount(),
                discountAmount: try item.discountAmount(),
                lineTotal: try item.lineTotal()
            )
        },
        numbersFrom: 1
    )

    let telemea = round.telemea
    let before = try telemea.lineTotalBeforeDiscount()
    let nine = try eur("9.00")
    let ten = try eur("10.00")
    let refused: ExpenseItem = .init(name: "Papanași", unitPrice: nine, split: .equal([carol]), discount: .init(value: .fixed(ten)))

    do {
        _ = try refused.lineTotal()
        preconditionFailure("the discount must be refused")
    } catch {
        print("""
            The scale reports \(telemea.quantity) kg as a double just below it; the quantity reads its shortest
            form, \(telemea.quantity), so the telemea costs exactly \(before) before its discount. Taking \(ten)
            off a \(nine) line is refused when the item is built:
              error: \(error.detail)
            """)
    }

    // 10 % of 14.70 is 1.47; 1.00 off each of three lemonades is 3.00; the papanași on the house leave a free line.
    try expect("14.70", before)
    try expect("1.47", telemea.discountAmount())
    try expect("13.23", telemea.lineTotal())
    try expect("3.00", round.lemonade.discountAmount())
    try expect("6.00", round.lemonade.lineTotal())
    try expect("9.00", round.papanasi.discountAmount())
    try expect("0.00", round.papanasi.lineTotal())
}

private func main() throws(EranosError) {
    let group: ExpenseGroup = try .init(name: "Dinner at Caru' cu Bere", currency: euro)
    let ana = try group.add(Member(firstName: "Ana"))
    let bob = try group.add(Member(firstName: "Bob"))
    let carol = try group.add(Member(firstName: "Carol"))
    let day: CalendarDate = try .init(year: 2026, month: 9, day: 23)

    title("\(group.name): an itemised bill")
    print("""
        Three friends share a Romanian dinner. Instead of splitting the whole bill evenly,
        every line of the receipt is split among the people who had it.
        """)

    section("1. The receipt")
    printTable(
        try receipt(ana, bob, carol).map { item throws(EranosError) in
            LineRow(
                name: item.name,
                participants: try names(group, item.split.members),
                quantity: item.quantity,
                unitPrice: item.unitPrice,
                lineTotal: try item.lineTotal()
            )
        },
        numbersFrom: 2
    )
    print("""
        The papanași are split by parts: Carol ate two of the three. The line totals add up
        to 54.00 EUR, and the expense's amount must match them exactly.
        """)

    section("2. Who ordered what, and the tip")
    // The dinner, its tip of 10 % shared by `distribution`.
    let bill = { (distribution: TipDistribution) throws(EranosError) -> Expense in
        Expense(
            name: "Dinner",
            cost: .local(try eur("54.00")),
            payers: .equal([ana]),
            split: .itemised(try receipt(ana, bob, carol)),
            date: day,
            tip: .init(value: .percentage(try .init(parsing: "10")), distribution: distribution)
        )
    }
    let untipped: Expense = .init(name: "Dinner", cost: .local(try eur("54.00")), payers: .equal([ana]), split: .itemised(try receipt(ana, bob, carol)), date: day)
    let ordered = try preview(group, untipped)
    let proportional = try group.add(try bill(.proportional))
    let byConsumption = try group.shares(of: proportional)
    let even = try preview(group, try bill(.equal))

    print("""
        Ana paid the bill plus a 10 % tip (\(byConsumption?.tip.description ?? "?")). A tip can be shared in proportion to what
        each person ordered, or equally; both are shown:
        """)

    var rows: [TipRow] = []

    for member in [ana, bob, carol] {
        guard let subtotal = consumed(ordered, member),
              let proportionalTotal = consumed(byConsumption, member),
              let equalTotal = consumed(even, member) else {
            preconditionFailure("every member ordered")
        }

        rows.append(
            .init(
                name: try names(group, [member]),
                subtotal: subtotal,
                proportionalTip: try proportionalTotal.subtracting(subtotal),
                proportionalTotal: proportionalTotal,
                equalTip: try equalTotal.subtracting(subtotal),
                equalTotal: equalTotal
            )
        )
    }

    printTable(rows, numbersFrom: 1)
    print("""
        By consumption, Carol, who ordered the most, adds the largest part of the tip;
        shared equally, everyone adds the same 1.80.
        """)

    section("3. A total that does not match is refused")

    do {
        _ = try group.add(Expense(name: "Dinner", cost: .local(try eur("55.00")), payers: .equal([ana]), split: .itemised(try receipt(ana, bob, carol)), date: day))
        preconditionFailure("the mismatch must be refused")
    } catch {
        print("""
            An amount of 55.00 EUR with these lines is refused when the expense is built:
              error: \(error.detail)
            """)
    }

    try weighedLinesAndDiscounts(ana, bob, carol)

    // Subtotals: Ana 8 + 3 + 3 = 14.00, Bob 14 + 3 = 17.00, Carol 14 + 6 + 3 = 23.00. A proportional tip adds 10 % to each;
    // an equal one 1.80 to everyone.
    try expect("15.40", consumed(byConsumption, ana))
    try expect("18.70", consumed(byConsumption, bob))
    try expect("25.30", consumed(byConsumption, carol))
    try expect("24.80", consumed(even, carol))
    try expect("59.40", even?.total)
}

try main()
