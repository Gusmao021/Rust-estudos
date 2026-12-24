pub struct Registro<T> {
    id: u32,
    item: T,
}

impl<T> Registro<T> {
    pub fn new(id: u32, item: T) -> Self {
        Self { id: id, item: item }
    }

    pub fn item(&self) -> &T {
        &self.item
    }

    pub fn id(&self) -> u32 {
        self.id
    }
}
