//! little-endian reader
pub struct Rd<'a> { pub d: &'a [u8], pub p: usize }
impl<'a> Rd<'a> {
    pub fn new(d: &'a [u8]) -> Self { Rd { d, p: 0 } }
    pub fn at(d: &'a [u8], p: usize) -> Self { Rd { d, p } }
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.p + n > self.d.len() { return Err(format!("file ends early (need {} bytes at {})", n, self.p)); }
        let s = &self.d[self.p..self.p + n]; self.p += n; Ok(s)
    }
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], String> { self.take(n) }
    pub fn u8(&mut self) -> Result<u8, String> { Ok(self.take(1)?[0]) }
    pub fn i8(&mut self) -> Result<i8, String> { Ok(self.take(1)?[0] as i8) }
    pub fn u16(&mut self) -> Result<u16, String> { Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap())) }
    pub fn i16(&mut self) -> Result<i16, String> { Ok(i16::from_le_bytes(self.take(2)?.try_into().unwrap())) }
    pub fn u32(&mut self) -> Result<u32, String> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    pub fn i32(&mut self) -> Result<i32, String> { Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    pub fn u64(&mut self) -> Result<u64, String> { Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap())) }
    pub fn i64(&mut self) -> Result<i64, String> { Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap())) }
    pub fn f32(&mut self) -> Result<f32, String> { Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    pub fn v3(&mut self) -> Result<[f64; 3], String> { Ok([self.f32()? as f64, self.f32()? as f64, self.f32()? as f64]) }
    pub fn skip(&mut self, n: usize) -> Result<(), String> { self.take(n).map(|_| ()) }
}
pub fn u16_at(d: &[u8], o: usize) -> u16 { u16::from_le_bytes(d[o..o + 2].try_into().unwrap()) }
pub fn u32_at(d: &[u8], o: usize) -> u32 { u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) }
pub fn u64_at(d: &[u8], o: usize) -> u64 { u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) }
pub fn f32_at(d: &[u8], o: usize) -> f32 { f32::from_le_bytes(d[o..o + 4].try_into().unwrap()) }
