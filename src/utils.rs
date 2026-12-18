//! Utility Functions (string conversions, etc.)

use crate::core::types::*;

/// Convert dB value to string
pub fn dB2string(value: f32, text: &mut [u8], max_len: VstInt32) {
    if value <= 0.0 {
        vst_strncpy(text, b"-oo");
    } else {
        let db = 20.0 * libm::log10f(value);
        float2string(db, text, max_len);
    }
}

/// Convert frequency (samples) to Hz string
pub fn Hz2string(samples: f32, text: &mut [u8], max_len: VstInt32, sample_rate: f32) {
    if samples == 0.0 {
        float2string(0.0, text, max_len);
    } else {
        float2string(sample_rate / samples, text, max_len);
    }
}

/// Convert samples to milliseconds string
pub fn ms2string(samples: f32, text: &mut [u8], max_len: VstInt32, sample_rate: f32) {
    float2string(samples * 1000.0 / sample_rate, text, max_len);
}

/// Convert float to string (matches VST SDK implementation)
pub fn float2string(mut value: f32, text: &mut [u8], max_len: VstInt32) {
    let max_len = max_len as usize;
    let mut c = 0;
    let mut neg = false;
    
    if value < 0.0 {
        neg = true;
        value = -value;
        c += 1;
        if value > 9999999.0 {
            vst_strncpy(text, b"Huge!");
            return;
        }
    } else if value > 99999999.0 {
        vst_strncpy(text, b"Huge!");
        return;
    }
    
    // Check if value is an integer (no fractional part)
    let is_integer = value.fract() == 0.0;
    
    let mut string = [0u8; 32];
    let mut s = 31;
    string[s] = 0;
    
    if !is_integer {
        s -= 1;
        string[s] = b'.';
        c += 1;
    }
    
    let integ = value.floor();
    let mut i10 = integ % 10.0;
    s -= 1;
    string[s] = (i10 as u8) + b'0';
    let mut integ = integ / 10.0;
    c += 1;
    
    while integ >= 1.0 && c < 8 {
        i10 = integ % 10.0;
        s -= 1;
        string[s] = (i10 as u8) + b'0';
        integ /= 10.0;
        c += 1;
    }
    
    if neg {
        s -= 1;
        string[s] = b'-';
    }
    
    let start = s;
    let end = core::cmp::min(start + max_len, 32);
    vst_strncpy(text, &string[start..end]);
    
    if c >= 8 || is_integer {
        return;
    }
    
    // Fractional part
    s = 31;
    string[s] = 0;
    let mut mantissa = value % 1.0;
    mantissa *= 10.0_f32.powi(8 - c as i32);
    
    while c < 8 {
        if mantissa <= 0.0 {
            string[s] = b'0';
        } else {
            let m10 = mantissa % 10.0;
            string[s] = (m10 as u8) + b'0';
            mantissa /= 10.0;
        }
        s -= 1;
        c += 1;
    }
    
    // Trim trailing zeros from fractional part
    let mut frac_end = 31;
    while frac_end > s + 1 && string[frac_end] == b'0' {
        frac_end -= 1;
    }
    
    // If all fractional digits are zero, don't add the decimal point
    if frac_end > s + 1 {
        vst_strncat(text, &string[s+1..=frac_end]);
    }
}

/// Convert integer to string
pub fn int2string(mut value: VstInt32, text: &mut [u8], max_len: VstInt32) {
    let max_len = max_len as usize;
    
    if value >= 100000000 {
        vst_strncpy(text, b"Huge!");
        return;
    }
    
    if value == 0 {
        vst_strncpy(text, b"0");
        return;
    }
    
    if value < 0 {
        vst_strncpy(text, b"-");
        value = -value;
    } else {
        vst_strncpy(text, b"");
    }
    
    let mut state = false;
    for div in [100000000, 10000000, 1000000, 100000, 10000, 1000, 100, 10, 1] {
        let digit = value / div;
        value -= digit * div;
        if state || digit > 0 {
            let temp = [(digit as u8) + b'0', 0];
            vst_strncat(text, &temp);
            state = true;
        }
    }
}

/// String copy with null termination
pub fn vst_strncpy(dst: &mut [u8], src: &[u8]) {
    let len = core::cmp::min(dst.len(), src.len());
    dst[..len].copy_from_slice(&src[..len]);
    if len < dst.len() {
        dst[len] = 0;
    }
}

/// String concatenation with null termination
pub fn vst_strncat(dst: &mut [u8], src: &[u8]) {
    let dst_len = dst.iter().position(|&b| b == 0).unwrap_or(dst.len());
    let remaining = dst.len().saturating_sub(dst_len + 1);
    let len = core::cmp::min(remaining, src.len());
    dst[dst_len..dst_len + len].copy_from_slice(&src[..len]);
    if dst_len + len < dst.len() {
        dst[dst_len + len] = 0;
    }
}

/// Compare strings (case insensitive)
pub fn vst_strnicmp(s1: &[u8], s2: &[u8], max_len: usize) -> i32 {
    for i in 0..max_len {
        let c1 = s1.get(i).copied().unwrap_or(0);
        let c2 = s2.get(i).copied().unwrap_or(0);
        
        if c1 == 0 || c2 == 0 {
            return c1 as i32 - c2 as i32;
        }
        
        let c1_lower = c1.to_ascii_lowercase();
        let c2_lower = c2.to_ascii_lowercase();
        
        if c1_lower != c2_lower {
            return c1_lower as i32 - c2_lower as i32;
        }
    }
    0
}

/// Find substring (case insensitive)
pub fn vst_stristr(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    
    for i in 0..=haystack.len().saturating_sub(needle.len()) {
        let mut found = true;
        for j in 0..needle.len() {
            if haystack[i + j].to_ascii_lowercase() != needle[j].to_ascii_lowercase() {
                found = false;
                break;
            }
        }
        if found {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dB2string() {
        let mut text = [0u8; 32];
        
        dB2string(1.0, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "0");
        
        dB2string(0.5, &mut text, 32);
        let s = core::str::from_utf8(&text).unwrap().trim_end_matches('\0');
        assert!(s.starts_with("-6"));
        
        dB2string(0.0, &mut text, 32);
        let s = core::str::from_utf8(&text).unwrap();
        let end = s.find('\0').unwrap_or(s.len());
        assert_eq!(&s[..end], "-oo");
        
        dB2string(-1.0, &mut text, 32);
        let s = core::str::from_utf8(&text).unwrap();
        let end = s.find('\0').unwrap_or(s.len());
        assert_eq!(&s[..end], "-oo");
    }
    
    #[test]
    fn test_float2string() {
        let mut text = [0u8; 32];
        
        float2string(0.0, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "0");
        
        float2string(1.0, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "1");
        
        float2string(123.456, &mut text, 32);
        let s = core::str::from_utf8(&text).unwrap().trim_end_matches('\0');
        assert!(s.starts_with("123.45"));
        
        float2string(-123.456, &mut text, 32);
        let s = core::str::from_utf8(&text).unwrap().trim_end_matches('\0');
        assert!(s.starts_with("-123.45"));
    }
    
    #[test]
    fn test_int2string() {
        let mut text = [0u8; 32];
        
        int2string(0, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "0");
        
        int2string(12345, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "12345");
        
        int2string(-12345, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "-12345");
    }
    
    #[test]
    fn test_strnicmp() {
        assert_eq!(vst_strnicmp(b"Hello", b"hello", 5), 0);
        assert_eq!(vst_strnicmp(b"Hello", b"World", 5), ('H' as i32) - ('W' as i32));
        assert_eq!(vst_strnicmp(b"Test", b"Testing", 4), 0);
    }
    
    #[test]
    fn test_stristr() {
        assert_eq!(vst_stristr(b"Hello World", b"world"), Some(6));
        assert_eq!(vst_stristr(b"Hello World", b"WORLD"), Some(6));
        assert_eq!(vst_stristr(b"Hello", b"World"), None);
        assert_eq!(vst_stristr(b"Hello", b""), Some(0));
    }
}