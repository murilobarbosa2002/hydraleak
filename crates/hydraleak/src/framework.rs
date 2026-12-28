use crate::extraction::Extraction;
use crate::inertia;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framework {
    Inertia,
}

impl Framework {
    pub const ALL: [Self; 1] = [Self::Inertia];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Inertia => "Inertia",
        }
    }

    #[must_use]
    pub fn extract(self, html: &str) -> Extraction {
        match self {
            Self::Inertia => inertia::extract(html),
        }
    }
}
