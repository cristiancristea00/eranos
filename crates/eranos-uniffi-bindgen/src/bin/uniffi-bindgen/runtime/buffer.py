class _UniffiRustBufferStream:
    """
    Reads the bytes of a _UniffiRustBuffer, which it copies out in one piece: a slice of bytes and an unpacking at an offset
    cost less than a slice through the buffer's ctypes pointer, which the runtime of UniFFI takes for every value.
    """

    __slots__ = ("data", "offset")

    def __init__(self, data, len):
        # The pointer of an empty buffer may be null.
        self.data = ctypes.string_at(data, len) if len > 0 else b""
        self.offset = 0

    @classmethod
    def from_rust_buffer(cls, buf):
        return cls(buf.data, buf.len)

    def remaining(self):
        return len(self.data) - self.offset

    def read(self, size):
        end = self.offset + size
        if end > len(self.data):
            raise InternalError("read past end of rust buffer")
        data = self.data[self.offset:end]
        self.offset = end
        return data

    # Each number is unpacked by a method bound when the class is made, a default that no call gives, so that a read looks up
    # no format; it raises struct.error past the end of the data.

    def read_i8(self, _unpack=struct.Struct(">b").unpack_from):
        offset = self.offset
        self.offset = offset + 1
        return _unpack(self.data, offset)[0]

    def read_u8(self, _unpack=struct.Struct(">B").unpack_from):
        offset = self.offset
        self.offset = offset + 1
        return _unpack(self.data, offset)[0]

    def read_i16(self, _unpack=struct.Struct(">h").unpack_from):
        offset = self.offset
        self.offset = offset + 2
        return _unpack(self.data, offset)[0]

    def read_u16(self, _unpack=struct.Struct(">H").unpack_from):
        offset = self.offset
        self.offset = offset + 2
        return _unpack(self.data, offset)[0]

    def read_i32(self, _unpack=struct.Struct(">i").unpack_from):
        offset = self.offset
        self.offset = offset + 4
        return _unpack(self.data, offset)[0]

    def read_u32(self, _unpack=struct.Struct(">I").unpack_from):
        offset = self.offset
        self.offset = offset + 4
        return _unpack(self.data, offset)[0]

    def read_i64(self, _unpack=struct.Struct(">q").unpack_from):
        offset = self.offset
        self.offset = offset + 8
        return _unpack(self.data, offset)[0]

    def read_u64(self, _unpack=struct.Struct(">Q").unpack_from):
        offset = self.offset
        self.offset = offset + 8
        return _unpack(self.data, offset)[0]

    def read_float(self, _unpack=struct.Struct(">f").unpack_from):
        offset = self.offset
        self.offset = offset + 4
        return _unpack(self.data, offset)[0]

    def read_double(self, _unpack=struct.Struct(">d").unpack_from):
        offset = self.offset
        self.offset = offset + 8
        return _unpack(self.data, offset)[0]

class _UniffiRustBufferBuilder:
    """
    Collects the bytes of a _UniffiRustBuffer in Python and allocates the buffer once they are complete, so that growing it
    calls no library function.
    """

    __slots__ = ("data", "write")

    def __init__(self):
        self.data = bytearray()
        self.write = self.data.extend

    def finalize(self):
        size = len(self.data)
        rbuf = _UniffiRustBuffer.alloc(size)
        if size > 0:
            ctypes.memmove(rbuf.data, bytes(self.data), size)
        rbuf.len = size
        return rbuf

    def discard(self):
        # No buffer is allocated before finalize, which hands it over.
        pass

    def write_i8(self, v, _pack=struct.Struct(">b").pack):
        self.write(_pack(v))

    def write_u8(self, v, _pack=struct.Struct(">B").pack):
        self.write(_pack(v))

    def write_i16(self, v, _pack=struct.Struct(">h").pack):
        self.write(_pack(v))

    def write_u16(self, v, _pack=struct.Struct(">H").pack):
        self.write(_pack(v))

    def write_i32(self, v, _pack=struct.Struct(">i").pack):
        self.write(_pack(v))

    def write_u32(self, v, _pack=struct.Struct(">I").pack):
        self.write(_pack(v))

    def write_i64(self, v, _pack=struct.Struct(">q").pack):
        self.write(_pack(v))

    def write_u64(self, v, _pack=struct.Struct(">Q").pack):
        self.write(_pack(v))

    def write_float(self, v, _pack=struct.Struct(">f").pack):
        self.write(_pack(v))

    def write_double(self, v, _pack=struct.Struct(">d").pack):
        self.write(_pack(v))

    def write_c_size_t(self, v, _pack=struct.Struct("@N").pack):
        self.write(_pack(v))

