pub mod ovk;

use crate::{client::Client, methods::ovk::OvkCategory};

impl Client {
    pub fn ovk(&self) -> OvkCategory<'_> {
        OvkCategory::new(self)
    }
}
