pub trait Region: Clone + PartialEq + Default + 'static {
    type Output;

    fn render(&self) -> Self::Output;
}
