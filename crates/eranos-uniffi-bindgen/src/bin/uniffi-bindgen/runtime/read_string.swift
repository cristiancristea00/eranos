    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> String {
        let len: Int32 = try readInt(&buf)
        let start = buf.offset
        let end = start + Int(len)
        guard len >= 0, buf.data.count >= end else {
            throw UniffiInternalError.bufferOverflow
        }
        buf.offset = end
        // Decoded where it lies, without an array of its bytes in between, and by Swift's native decoder, which keeps a
        // leading U+FEFF, as `lift` does.
        return buf.data.withUnsafeBytes { String(decoding: UnsafeRawBufferPointer(rebasing: $0[start..<end]), as: UTF8.self) }
    }

