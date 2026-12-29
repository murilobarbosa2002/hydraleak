use crate::extraction::Extraction;
use crate::inertia;
use crate::livewire;
use crate::next_pages_router;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framework {
    Inertia,
    Livewire,
    NextPagesRouter,
}

impl Framework {
    pub const ALL: [Self; 3] = [Self::Inertia, Self::Livewire, Self::NextPagesRouter];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Inertia => "Inertia",
            Self::Livewire => "Livewire",
            Self::NextPagesRouter => "Next.js (Pages Router)",
        }
    }

    #[must_use]
    pub fn extract(self, html: &str) -> Extraction {
        match self {
            Self::Inertia => inertia::extract(html),
            Self::Livewire => livewire::extract(html),
            Self::NextPagesRouter => next_pages_router::extract(html),
        }
    }
}
