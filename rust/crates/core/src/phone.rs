/// A phone paired with this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phone {
    /// What its owner calls it, like "Maya's phone".
    pub name: String,
    /// Brand and model, like "Google Pixel 9".
    pub model: String,
}
