private import EranosGenerated

// The group's own details: its identifier, name, currency, note, language, and saved form.
public extension ExpenseGroup {
    /// The group's identifier.
    var id: ExpenseGroup.ID {
        .init(rawValue: self.handle.id())
    }

    /// The group's identifier.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func id() async throws(EranosError) -> ExpenseGroup.ID {
        try await converting { cancellation in
            .init(rawValue: try await self.handle.idAsync(cancellation: cancellation))
        }
    }

    /// The group's name.
    var name: String {
        self.handle.name()
    }

    /// The group's name.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func name() async throws(EranosError) -> String {
        try await converting { cancellation in
            try await self.handle.nameAsync(cancellation: cancellation)
        }
    }

    /// Renames the group.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/emptyName`` for a blank
    ///   name.
    func rename(to name: String) throws(EranosError) {
        try converting { try self.handle.setName(name: name) }
    }

    /// Renames the group.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/emptyName`` for a blank name;
    ///   ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func rename(to name: String) async throws(EranosError) {
        try await converting { cancellation in
            try await self.handle.setNameAsync(name: name, cancellation: cancellation)
        }
    }

    /// The group currency, which every total is in.
    var currency: CurrencyCode {
        .init(self.handle.currency())
    }

    /// The group currency, which every total is in.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func currency() async throws(EranosError) -> CurrencyCode {
        try await converting { cancellation in
            .init(try await self.handle.currencyAsync(cancellation: cancellation))
        }
    }

    /// Moves the group to `currency`, converting every entry with the rate `rates` gives its
    /// currency.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/missingExchangeRate(_:)``
    ///   for a currency in use without a rate, and ``ExpenseGroupFailure/unexpectedExchangeRate`` for a rate
    ///   of the new group currency.
    func changeCurrency(to currency: CurrencyCode, rates: [CurrencyCode: ExchangeRate]) throws(EranosError) {
        try converting { try self.handle.changeCurrency(currency: currency.code, rates: rates.map { source, rate in .init(currency: source.code, rate: rate.description) }) }
    }

    /// Moves the group to `currency`, converting every entry with the rate `rates` gives its
    /// currency.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/missingExchangeRate(_:)`` for
    ///   a currency in use without a rate, and ``ExpenseGroupFailure/unexpectedExchangeRate`` for a rate of
    ///   the new group currency; ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func changeCurrency(to currency: CurrencyCode, rates: [CurrencyCode: ExchangeRate]) async throws(EranosError) {
        try await converting { cancellation in
            try await self.handle.changeCurrencyAsync(currency: currency.code, rates: rates.map { source, rate in .init(currency: source.code, rate: rate.description) }, cancellation: cancellation)
        }
    }

    /// The group's note.
    var note: String? {
        self.handle.note()
    }

    /// The group's note.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func note() async throws(EranosError) -> String? {
        try await converting { cancellation in
            try await self.handle.noteAsync(cancellation: cancellation)
        }
    }

    /// Sets the group's note, trimmed; nil or blank text clears it.
    func changeNote(to note: String?) {
        self.handle.setNote(note: note)
    }

    /// Sets the group's note, trimmed; nil or blank text clears it.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func changeNote(to note: String?) async throws(EranosError) {
        try await converting { cancellation in
            try await self.handle.setNoteAsync(note: note, cancellation: cancellation)
        }
    }

    /// The language the apps show the group in.
    var language: Language? {
        self.handle.language().map { .init(known: $0) }
    }

    /// The language the apps show the group in.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func language() async throws(EranosError) -> Language? {
        try await converting { cancellation in
            try await self.handle.languageAsync(cancellation: cancellation).map { .init(known: $0) }
        }
    }

    /// Sets the language the apps show the group in, or clears it with nil.
    ///
    /// - Throws: Nothing on the platforms the package builds for: the call it makes can fail only on wasm,
    ///   where another call can hold the lock.
    func changeLanguage(to language: Language?) throws(EranosError) {
        try converting { try self.handle.setLanguage(language: language?.description) }
    }

    /// Sets the language the apps show the group in, or clears it with nil.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func changeLanguage(to language: Language?) async throws(EranosError) {
        try await converting { cancellation in
            try await self.handle.setLanguageAsync(language: language?.description, cancellation: cancellation)
        }
    }

    /// The group in its saved form, as JSON, which `ExpenseGroup.load(_:)` reads back.
    func save() -> String {
        self.handle.save()
    }

    /// The group in its saved form, as JSON, which `ExpenseGroup.load(_:)` reads back.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func save() async throws(EranosError) -> String {
        try await converting { cancellation in
            try await self.handle.saveAsync(cancellation: cancellation)
        }
    }
}
