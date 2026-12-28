use crate::extraction::Extraction;
use crate::inertia;
use crate::next_pages_router;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framework {
    Inertia,
    NextPagesRouter,
}

impl Framework {
    pub const ALL: [Self; 2] = [Self::Inertia, Self::NextPagesRouter];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Inertia => "Inertia",
            Self::NextPagesRouter => "Next.js (Pages Router)",
        }
    }

    #[must_use]
    pub fn extract(self, html: &str) -> Extraction {
        match self {
            Self::Inertia => inertia::extract(html),
            Self::NextPagesRouter => next_pages_router::extract(html),
        }
    }
}
