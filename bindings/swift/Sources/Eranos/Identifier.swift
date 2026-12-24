private import func Darwin.memcmp
private import EranosGenerated

/// The identifier of an entity of type `Entity`: the text the app gave it, or the one the library
/// generated.
///
/// An identifier is text of at most 64 bytes of UTF-8, not empty, with no control character and no
/// whitespace at either end, such as the key of the app's own store; one ``generate()`` makes is a
/// UUID v7 in lowercase hyphenated form. ``init(_:)`` checks a text by these rules, which every
/// kind of identifier shares, and ``init(rawValue:)`` keeps it unchecked, for one the app stored;
/// the library checks the text when a call carries it.
///
/// The library compares identifiers byte for byte, so case matters, and so does this type: two
/// texts that `String` holds equal, such as "é" written as one character or as "e" and a combining
/// accent, are two identifiers.
///
/// Every entity has an identifier type of its own, `Member.ID`, `Expense.ID`, and the like, so an
/// expense's identifier cannot stand where a member's is expected. An identifier encodes as its
/// text and decodes through ``init(rawValue:)``, unchecked, as one the app stored.
public struct Identifier<Entity>: Hashable, Sendable, RawRepresentable, Codable, CustomStringConvertible {
    /// The identifier's text, as the library holds it.
    public let rawValue: String

    /// The identifier written `text`, as it is: not trimmed, and in its case.
    ///
    /// - Throws: ``EranosError/id(_:detail:)`` naming the first rule the text breaks:
    ///   ``IDFailure/empty``, ``IDFailure/tooLong`` for more than 64 bytes of UTF-8,
    ///   ``IDFailure/controlCharacter``, and ``IDFailure/surroundingWhitespace``.
    public init(_ text: String) throws(EranosError) {
        self.rawValue = try converting { try EranosGenerated.identifierParse(text: text) }
    }

    /// The identifier written `rawValue`, unchecked.
    public init(rawValue: String) {
        self.rawValue = rawValue
    }

    /// A new identifier, which ``init(_:)`` accepts: a UUID v7 in lowercase hyphenated form.
    ///
    /// Every kind of identifier draws from the one generator of the library, so identifiers
    /// generated one after another are in increasing order, whichever kind each stands for.
    public static func generate() -> Self {
        .init(rawValue: EranosGenerated.identifierGenerate())
    }

    /// The identifier's text.
    public var description: String {
        self.rawValue
    }

    /// Whether `left` and `right` are the same identifier: the same bytes of UTF-8, as the library
    /// compares them.
    public static func == (left: Self, right: Self) -> Bool {
        // The bytes in one call to `memcmp`, since `elementsEqual` takes them out of both texts one
        // by one. Safe, since it reads as many bytes as both texts have. The copies share the texts'
        // storage; `withUTF8` changes one only to make a text bridged from Foundation contiguous.
        var leftText = left.rawValue
        var rightText = right.rawValue

        return leftText.withUTF8 { leftBytes in
            rightText.withUTF8 { rightBytes in
                unsafe leftBytes.count == rightBytes.count && 0 == memcmp(leftBytes.baseAddress, rightBytes.baseAddress, leftBytes.count)
            }
        }
    }

    /// Feeds the identifier's bytes of UTF-8 to `hasher`, so that equal identifiers hash alike.
    public func hash(into hasher: inout Hasher) {
        // One call for all the bytes, since a call for each byte mixes every one into the hasher's
        // state on its own. The copy shares the text's storage; `withUTF8` changes it only to make
        // a text bridged from Foundation contiguous.
        var text = self.rawValue
        text.withUTF8 { bytes in unsafe hasher.combine(bytes: .init(bytes)) }

        // No byte of UTF-8 is 0xFF, so the bytes never run into those of what is hashed next.
        hasher.combine(0xFF as UInt8)
    }
}
