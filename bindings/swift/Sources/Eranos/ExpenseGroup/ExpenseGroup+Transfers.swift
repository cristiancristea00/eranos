private import EranosGenerated

// The group's transfers.
public extension ExpenseGroup {
    /// Every transfer, in identifier order, which is creation order for generated identifiers.
    func transfers() -> [Transfer] {
        self.handle.transfers().map(Transfer.init)
    }

    /// Every transfer, in identifier order, which is creation order for generated identifiers.
    ///
    /// - Throws: ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func transfers() async throws(EranosError) -> [Transfer] {
        try await converting { cancellation in
            try await self.handle.transfersAsync(cancellation: cancellation).map(Transfer.init)
        }
    }

    /// The transfer with the identifier `id`, if the group holds it.
    ///
    /// - Throws: ``EranosError/id(_:detail:)`` for an identifier that is not one.
    func transfer(withID id: Transfer.ID) throws(EranosError) -> Transfer? {
        try converting { try self.handle.transfer(id: id.rawValue).map(Transfer.init) }
    }

    /// The transfer with the identifier `id`, if the group holds it.
    ///
    /// - Throws: ``EranosError/id(_:detail:)`` for an identifier that is not one;
    ///   ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func transfer(withID id: Transfer.ID) async throws(EranosError) -> Transfer? {
        try await converting { cancellation in
            try await self.handle.transferAsync(id: id.rawValue, cancellation: cancellation).map(Transfer.init)
        }
    }

    /// The amount in the group currency of the transfer with the identifier `id`, if the group
    /// holds it.
    ///
    /// - Throws: ``EranosError/id(_:detail:)`` for an identifier that is not one.
    func amount(of id: Transfer.ID) throws(EranosError) -> Money? {
        try converting { try self.handle.transferAmount(id: id.rawValue).map(Money.init) }
    }

    /// The amount in the group currency of the transfer with the identifier `id`, if the group
    /// holds it.
    ///
    /// - Throws: ``EranosError/id(_:detail:)`` for an identifier that is not one;
    ///   ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    func amount(of id: Transfer.ID) async throws(EranosError) -> Money? {
        try await converting { cancellation in
            try await self.handle.transferAmountAsync(id: id.rawValue, cancellation: cancellation).map(Money.init)
        }
    }

    /// Adds `transfer` under its identifier, and returns the identifier.
    ///
    /// - Throws: ``EranosError/id(_:detail:)`` for an identifier the rules refuse,
    ///   ``EranosError/transfer(_:detail:)`` for a transfer that does not build, such as
    ///   ``TransferFailure/sameMember``, and ``EranosError/expenseGroup(_:detail:)`` with
    ///   ``ExpenseGroupFailure/duplicateTransfer(_:)`` for an identifier the group holds, or
    ///   ``ExpenseGroupFailure/unknownMember(_:)``.
    @discardableResult
    func add(_ transfer: Transfer) throws(EranosError) -> Transfer.ID {
        try converting { .init(rawValue: try self.handle.addTransfer(transfer: transfer.generated)) }
    }

    /// Adds `transfer` under its identifier, and returns the identifier.
    ///
    /// - Throws: ``EranosError/id(_:detail:)`` for an identifier the rules refuse,
    ///   ``EranosError/transfer(_:detail:)`` for a transfer that does not build, such as
    ///   ``TransferFailure/sameMember``, and ``EranosError/expenseGroup(_:detail:)`` with
    ///   ``ExpenseGroupFailure/duplicateTransfer(_:)`` for an identifier the group holds, or
    ///   ``ExpenseGroupFailure/unknownMember(_:)``; ``EranosError/cancelled(detail:)`` when the task is
    ///   cancelled first.
    @discardableResult
    func add(_ transfer: Transfer) async throws(EranosError) -> Transfer.ID {
        try await converting { cancellation in
            .init(rawValue: try await self.handle.addTransferAsync(transfer: transfer.generated, cancellation: cancellation))
        }
    }

    /// Replaces the transfer that `transfer` names by its identifier, and returns it as it was.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/unknownTransfer(_:)`` for
    ///   an identifier the group does not hold, and the failures of adding one.
    @discardableResult
    func replace(_ transfer: Transfer) throws(EranosError) -> Transfer {
        try converting { .init(try self.handle.replaceTransfer(transfer: transfer.generated)) }
    }

    /// Replaces the transfer that `transfer` names by its identifier, and returns it as it was.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/unknownTransfer(_:)``
    ///   for an identifier the group does not hold, and the failures of adding one;
    ///   ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    @discardableResult
    func replace(_ transfer: Transfer) async throws(EranosError) -> Transfer {
        try await converting { cancellation in
            .init(try await self.handle.replaceTransferAsync(transfer: transfer.generated, cancellation: cancellation))
        }
    }

    /// Removes the transfer with the identifier `id` and returns it.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/unknownTransfer(_:)``.
    @discardableResult
    func remove(_ id: Transfer.ID) throws(EranosError) -> Transfer {
        try converting { .init(try self.handle.removeTransfer(id: id.rawValue)) }
    }

    /// Removes the transfer with the identifier `id` and returns it.
    ///
    /// - Throws: ``EranosError/expenseGroup(_:detail:)`` with ``ExpenseGroupFailure/unknownTransfer(_:)``;
    ///   ``EranosError/cancelled(detail:)`` when the task is cancelled first.
    @discardableResult
    func remove(_ id: Transfer.ID) async throws(EranosError) -> Transfer {
        try await converting { cancellation in
            .init(try await self.handle.removeTransferAsync(id: id.rawValue, cancellation: cancellation))
        }
    }
}
