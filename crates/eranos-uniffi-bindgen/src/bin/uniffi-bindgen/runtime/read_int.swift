fileprivate func readInt<T: FixedWidthInteger>(_ reader: inout (data: Data, offset: Data.Index)) throws -> T {
    let start = reader.offset
    let end = start + MemoryLayout<T>.size
    guard reader.data.count >= end else {
        throw UniffiInternalError.bufferOverflow
    }
    // One unaligned load. The template copies the bytes with `Data.copyBytes(to:from:)`, which the compiler does not
    // specialise, so that every number read looks up the metadata of generic types.
    let value = reader.data.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: start, as: T.self) }
    reader.offset = end
    return T(bigEndian: value)
}

