fn frame_bytes(width: u32, height: u32) -> Option<u32> {
    width.checked_mul(height)?.checked_mul(2)
}

fn main() {
    let width = 64;
    let height = 8;
    match frame_bytes(width, height) {
        Some(n) => println!("{width} x {height} RGB565 = {n} bytes"),
        None => eprintln!("frame size overflow"),
    }
}

#[cfg(test)]
mod tests {
    use super::frame_bytes;

    #[test]
    fn counts_bytes_instead_of_pixels() {
        assert_eq!(frame_bytes(64, 8), Some(1024));
        assert_eq!(frame_bytes(1, 1), Some(2));
        assert_eq!(frame_bytes(0, 8), Some(0));
    }

    #[test]
    fn width_and_last_representable_frame() {
        assert_eq!(frame_bytes(65, 8), Some(1040));
        assert_eq!(frame_bytes(u32::MAX / 2, 1), Some(u32::MAX - 1));
        assert_eq!(frame_bytes(u32::MAX / 2 + 1, 1), None);
    }

    #[test]
    fn detects_overflow_in_both_steps() {
        assert_eq!(frame_bytes(u32::MAX, 2), None);
        assert_eq!(frame_bytes(u32::MAX, 1), None);
    }
}
