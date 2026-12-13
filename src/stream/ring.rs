/// Fixed-capacity byte queue over caller-provided storage.
pub struct Ring<'a> {
    data: &'a mut [u8],
    head: usize,
    len: usize,
}

impl<'a> Ring<'a> {
    pub const fn new(data: &'a mut [u8]) -> Self {
        Self {
            data,
            head: 0,
            len: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.data.len()
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn free(&self) -> usize {
        self.capacity() - self.len
    }

    pub fn peek(&self) -> &[u8] {
        let n = self.len.min(self.capacity() - self.head);
        &self.data[self.head..self.head + n]
    }

    pub fn consume(&mut self, count: usize) -> usize {
        let n = count.min(self.len);
        self.len -= n;
        self.head += n;
        if self.len == 0 {
            self.head = 0;
        } else if self.head >= self.capacity() {
            self.head -= self.capacity();
        }
        n
    }

    pub fn spare(&mut self) -> &mut [u8] {
        let mut tail = self.head + self.len;
        if tail >= self.capacity() {
            tail -= self.capacity();
        }
        let n = self.free().min(self.capacity() - tail);
        &mut self.data[tail..tail + n]
    }

    pub fn commit(&mut self, n: usize) {
        assert!(n <= self.free());
        self.len += n;
    }

    pub fn read(&mut self, out: &mut [u8]) -> usize {
        let total = self.len.min(out.len());
        let mut copied = 0;
        while copied < total {
            let src = self.peek();
            let n = src.len().min(total - copied);
            out[copied..copied + n].copy_from_slice(&src[..n]);
            self.consume(n);
            copied += n;
        }
        copied
    }

    pub fn write(&mut self, bytes: &[u8]) -> usize {
        let total = self.free().min(bytes.len());
        let mut copied = 0;
        while copied < total {
            let out = self.spare();
            let n = out.len().min(total - copied);
            out[..n].copy_from_slice(&bytes[copied..copied + n]);
            self.commit(n);
            copied += n;
        }
        copied
    }
}
