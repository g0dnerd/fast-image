pub trait ImageOps {
    fn resize(&self, new_width: u16, new_height: u16) -> Self;
    fn rotate90(&self) -> Self;
    fn flip_horizontal(&self) -> Self;
    fn flip_vertical(&self) -> Self;
}
