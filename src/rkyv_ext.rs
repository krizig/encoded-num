use bytes::Bytes;
use rkyv::{
    ser::{ScratchSpace, Serializer},
    vec::{ArchivedVec, VecResolver},
    with::{ArchiveWith, DeserializeWith, SerializeWith},
    Archived, Fallible,
};

pub struct WithBytes;

pub struct WithBytesResolver {
    len: usize,
    inner: VecResolver,
}

impl ArchiveWith<Bytes> for WithBytes {
    type Archived = ArchivedVec<u8>;
    type Resolver = WithBytesResolver;

    unsafe fn resolve_with(_: &Bytes, pos: usize, resolver: Self::Resolver, out: *mut Self::Archived) {
        ArchivedVec::resolve_from_len(resolver.len, pos, resolver.inner, out);
    }
}

impl<S: ScratchSpace + Fallible + Serializer + Sized> SerializeWith<Bytes, WithBytesSerializer<S>> for WithBytes {
    fn serialize_with(field: &Bytes, serializer: &mut WithBytesSerializer<S>) -> Result<Self::Resolver, BytesSerializerError<<S as Fallible>::Error>> {
        let result: Vec<u8> = field.to_vec();

        Ok(WithBytesResolver {
            len: result.len(),
            inner: ArchivedVec::serialize_from_slice(result.as_slice(), serializer)?,
        })
    }
}

impl DeserializeWith<Archived<Vec<u8>>, Bytes, WithBytesDeserializer> for WithBytes {
    fn deserialize_with(field: &Archived<Vec<u8>>, _deserializer: &mut WithBytesDeserializer) -> Result<Bytes, WithBytesDeserializerError> {
        let result: Bytes = Bytes::from(field.to_vec());

        Ok(result)
    }
}

//
// The serializer has been implemented solely so that we can use our own error type
//
pub struct WithBytesSerializer<S> {
    inner: S,
}

impl<S> WithBytesSerializer<S> {
    pub fn into_inner(self) -> S {
        self.inner
    }
}

impl<S: Fallible> Fallible for WithBytesSerializer<S> {
    type Error = BytesSerializerError<S::Error>;
}

// Our Serializer impl just forwards everything down to the inner serializer.
impl<S: Serializer> Serializer for WithBytesSerializer<S> {
    #[inline]
    fn pos(&self) -> usize {
        self.inner.pos()
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.inner.write(bytes).map_err(BytesSerializerError::Inner)
    }
}

// A Default implementation will make it easier to construct our serializer in some cases.
impl<S: Default> Default for WithBytesSerializer<S> {
    fn default() -> Self {
        Self { inner: S::default() }
    }
}

#[derive(Debug)]
pub enum BytesSerializerError<E> {
    Inner(E),
    ComponentLengthError,
}

impl<S: Fallible + ScratchSpace> ScratchSpace for WithBytesSerializer<S> {
    unsafe fn push_scratch(&mut self, layout: std::alloc::Layout) -> Result<std::ptr::NonNull<[u8]>, Self::Error> {
        self.inner.push_scratch(layout).map_err(|e| BytesSerializerError::Inner(e))
    }

    unsafe fn pop_scratch(&mut self, ptr: std::ptr::NonNull<u8>, layout: std::alloc::Layout) -> Result<(), Self::Error> {
        self.inner.pop_scratch(ptr, layout).map_err(|e| BytesSerializerError::Inner(e))
    }
}

//
// The deserializer has been implemented solely so that we can use our own error type
//

pub struct WithBytesDeserializer {
    inner: rkyv::Infallible,
}

impl WithBytesDeserializer {
    pub fn into_inner(self) -> rkyv::Infallible {
        self.inner
    }
}

impl Fallible for WithBytesDeserializer {
    type Error = WithBytesDeserializerError;
}

impl Default for WithBytesDeserializer {
    fn default() -> Self {
        Self { inner: rkyv::Infallible::default() }
    }
}

#[derive(Debug)]
pub enum WithBytesDeserializerError {
    ComponentLengthError,
}

#[cfg(test)]
mod tests {
    use rkyv::{
        ser::{serializers::AllocSerializer, Serializer},
        Deserialize,
    };

    use crate::{
        rkyv_ext::{WithBytesDeserializer, WithBytesSerializer},
        EncodedBigUInt,
    };

    #[test]
    fn rkyv_test_simple() {
        std::env::set_var("RUST_BACKTRACE", "1");

        let num = EncodedBigUInt::from(10u64);

        let mut serializer = WithBytesSerializer::<AllocSerializer<1024>>::default();
        serializer.serialize_value(&num).unwrap();

        let bytes = serializer.into_inner().into_serializer().into_inner();

        let archived = unsafe { rkyv::archived_root::<EncodedBigUInt>(&bytes[..]) };

        assert_eq!(archived.bytes, num.bytes.to_vec());

        let mut deserializer: WithBytesDeserializer = WithBytesDeserializer::default();
        let deserialized: EncodedBigUInt = archived.deserialize(&mut deserializer).unwrap();
        assert_eq!(num, deserialized);
    }

    #[test]
    fn rkyv_test_u128() {
        std::env::set_var("RUST_BACKTRACE", "1");

        let num = EncodedBigUInt::from(4849234829348u128);

        let mut serializer = WithBytesSerializer::<AllocSerializer<1024>>::default();
        serializer.serialize_value(&num).unwrap();

        let bytes = serializer.into_inner().into_serializer().into_inner();

        let archived = unsafe { rkyv::archived_root::<EncodedBigUInt>(&bytes[..]) };

        assert_eq!(archived.bytes, num.bytes.to_vec());

        let mut deserializer: WithBytesDeserializer = WithBytesDeserializer::default();
        let deserialized: EncodedBigUInt = archived.deserialize(&mut deserializer).unwrap();
        assert_eq!(num, deserialized);
    }

    #[test]
    fn rkyv_test_usize() {
        std::env::set_var("RUST_BACKTRACE", "1");

        let num = EncodedBigUInt::from(4849234829348usize);

        let mut serializer = WithBytesSerializer::<AllocSerializer<1024>>::default();
        serializer.serialize_value(&num).unwrap();

        let bytes = serializer.into_inner().into_serializer().into_inner();

        let archived = unsafe { rkyv::archived_root::<EncodedBigUInt>(&bytes[..]) };

        assert_eq!(archived.bytes, num.bytes.to_vec());

        let mut deserializer: WithBytesDeserializer = WithBytesDeserializer::default();
        let deserialized: EncodedBigUInt = archived.deserialize(&mut deserializer).unwrap();
        assert_eq!(num, deserialized);
    }
}
