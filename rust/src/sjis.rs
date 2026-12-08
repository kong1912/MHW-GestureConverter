//! Shift-JIS (cp932) to text, for VMD bone and morph names
#[path = "sjis_table.rs"] mod table;
pub fn decode(b: &[u8]) -> String {
    let b = match b.iter().position(|&c| c == 0) { Some(n) => &b[..n], None => b };
    let mut s = String::new(); let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c < 0x80 { s.push(c as char); i += 1; }
        else if (0xA1..=0xDF).contains(&c) { s.push(char::from_u32(0xFF61 + (c - 0xA1) as u32).unwrap()); i += 1; }
        else if i + 1 < b.len() {
            let code = (c as u16) << 8 | b[i + 1] as u16;
            match table::TABLE.binary_search_by_key(&code, |e| e.0) { Ok(k) => s.push(char::from_u32(table::TABLE[k].1 as u32).unwrap_or('?')), Err(_) => s.push('?') }
            i += 2;
        } else { i += 1; } // cut in half at the 15-byte limit
    }
    s
}
