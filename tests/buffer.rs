use commkit::{ByteTransfer, Bytes, Deadline, Duration, Instant, MessageBuffer};

#[test]
fn failed_buffer_operations_preserve_payload_and_length() {
    let mut bytes = Bytes::<3>::new(&[1, 2]).unwrap();
    assert!(bytes.replace(&[8; 4]).is_err());
    assert_eq!(bytes.as_bytes(), &[1, 2]);
    assert!(bytes.set_len(4).is_err());
    assert_eq!(bytes.as_bytes(), &[1, 2]);
    let borrowed = &mut bytes;
    borrowed.replace(&[9, 8, 7]).unwrap();
    borrowed.clear();
    assert!(bytes.is_empty());
    assert!(Bytes::<0>::new(&[]).is_ok());
    assert!(Bytes::<0>::new(&[1]).is_err());
}

#[test]
fn deadline_expires_at_boundary() {
    let deadline = Deadline::after(Instant::from_ticks(10), Duration::from_ticks(20));
    assert!(!deadline.elapsed(Instant::from_ticks(29)));
    assert!(deadline.elapsed(Instant::from_ticks(30)));
}
