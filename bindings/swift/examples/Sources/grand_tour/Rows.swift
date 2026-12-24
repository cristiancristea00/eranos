// The rows of the tour's tables: a type for each table of the Rust example, with its headings and its column order.

internal import Eranos
private import Report

internal struct DetailRow: TableRow {
    internal static let headers = ["Detail", "Value"]

    internal let detail: String
    internal let value: String

    internal var cells: [String] {
        [self.detail, self.value]
    }
}

internal struct MemberRow: TableRow {
    internal static let headers = ["Member", "Email", "Phone", "Accounts"]

    internal let name: String
    internal let email: String
    internal let phone: String
    internal let accounts: String

    internal var cells: [String] {
        [self.name, self.email, self.phone, self.accounts]
    }
}

internal struct CheckRow: TableRow {
    internal static let headers = ["Input", "Checked as", "Result"]

    internal let input: String
    internal let kind: String
    internal let result: String

    internal var cells: [String] {
        [self.input, self.kind, self.result]
    }
}

internal struct RefusalRow: TableRow {
    internal static let headers = ["Change", "Refused with"]

    internal let change: String
    internal let error: String

    internal var cells: [String] {
        [self.change, self.error]
    }
}

internal struct ShareRow: TableRow {
    internal static let headers = ["Expense", "Split", "Member", "Paid", "Consumed"]

    internal let expense: String
    internal let how: String
    internal let members: String
    internal let paid: String
    internal let consumed: String

    internal var cells: [String] {
        [self.expense, self.how, self.members, self.paid, self.consumed]
    }
}

internal struct ItemRow: TableRow {
    internal static let headers = ["Item", "Shared by", "Quantity", "Unit price", "Line total"]

    internal let name: String
    internal let sharedBy: String
    internal let quantity: Quantity
    internal let unitPrice: Money
    internal let lineTotal: Money

    internal var cells: [String] {
        [self.name, self.sharedBy, "\(self.quantity)", "\(self.unitPrice)", "\(self.lineTotal)"]
    }
}

internal struct EntryRow: TableRow {
    internal static let headers = ["Entry", "Paid by", "Entered as", "Rate", "In the group currency"]

    internal let name: String
    internal let payer: String
    internal let original: Money
    internal let rate: ExchangeRate
    internal let converted: Money

    internal var cells: [String] {
        [self.name, self.payer, "\(self.original)", "\(self.rate)", "\(self.converted)"]
    }
}

internal struct EditRow: TableRow {
    internal static let headers = ["Entry", "Edit"]

    internal let entry: String
    internal let edit: String

    internal var cells: [String] {
        [self.entry, self.edit]
    }
}

internal struct BalanceRow: TableRow {
    internal static let headers = ["Member", "Paid", "Consumed", "Sent", "Received", "Balance"]

    internal let name: String
    internal let paid: Money
    internal let consumed: Money
    internal let sent: Money
    internal let received: Money
    internal let balance: Balance

    internal var cells: [String] {
        [self.name, "\(self.paid)", "\(self.consumed)", "\(self.sent)", "\(self.received)", "\(self.balance)"]
    }
}

internal struct StatusRow: TableRow {
    internal static let headers = ["Member", "Status", "Balance"]

    internal let name: String
    internal let status: String
    internal let balance: Balance

    internal var cells: [String] {
        [self.name, self.status, "\(self.balance)"]
    }
}

internal struct CategoryRow: TableRow {
    internal static let headers = ["Category", "Expenses", "Total"]

    internal let name: String
    internal let expenses: Int
    internal let total: Money

    internal var cells: [String] {
        [self.name, "\(self.expenses)", "\(self.total)"]
    }
}

internal struct MemberCategoryRow: TableRow {
    internal static let headers = ["Member", "Food", "Lodging", "Getting around", "Uncategorised"]

    internal let name: String
    internal let food: Money
    internal let lodging: Money
    internal let transport: Money
    internal let uncategorised: Money

    internal var cells: [String] {
        [self.name, "\(self.food)", "\(self.lodging)", "\(self.transport)", "\(self.uncategorised)"]
    }
}

internal struct StrategyRow: TableRow {
    internal static let headers = ["Strategy", "Computed by", "Payments"]

    internal let strategy: String
    internal let computedBy: String
    internal let payments: Int

    internal var cells: [String] {
        [self.strategy, self.computedBy, "\(self.payments)"]
    }
}

internal struct PaymentRow: TableRow {
    internal static let headers = ["From", "To", "Amount"]

    internal let sender: String
    internal let receiver: String
    internal let amount: Money

    internal var cells: [String] {
        [self.sender, self.receiver, "\(self.amount)"]
    }
}

internal struct LoadRow: TableRow {
    internal static let headers = ["Change to the file", "Message"]

    internal let change: String
    internal let message: String

    internal var cells: [String] {
        [self.change, self.message]
    }
}

internal struct CurrencyRow: TableRow {
    internal static let headers = ["Code", "Name", "Numeric code", "Decimal places"]

    internal let code: String
    internal let name: String
    internal let numericCode: Int
    internal let decimalPlaces: Int

    internal var cells: [String] {
        [self.code, self.name, "\(self.numericCode)", "\(self.decimalPlaces)"]
    }
}

internal struct ValueRow: TableRow {
    internal static let headers = ["Input", "Result"]

    internal let input: String
    internal let result: String

    internal var cells: [String] {
        [self.input, self.result]
    }
}
