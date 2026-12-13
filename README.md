# commkit

commkit provides `no_std` Rust traits for building communication stacks. A `DataLink` sends and receives packets, a `Transport` converts between packets and complete messages, and a `MessageChannel` gives applications the same interface over CAN with ISO-TP or UART with COBS.
