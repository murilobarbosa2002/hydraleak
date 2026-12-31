use crate::extraction::Extraction;
use crate::inertia;
use crate::livewire;
use crate::next_pages_router;
use crate::nuxt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Framework {
    Inertia,
    Livewire,
    NextPagesRouter,
    Nuxt,
}

impl Framework {
    pub const ALL: [Self; 4] = [
        Self::Inertia,
        Self::Livewire,
        Self::NextPagesRouter,
        Self::Nuxt,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Inertia => "Inertia",
            Self::Livewire => "Livewire",
            Self::NextPagesRouter => "Next.js (Pages Router)",
            Self::Nuxt => "Nuxt",
        }
    }

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Inertia => "inertia",
            Self::Livewire => "livewire",
            Self::NextPagesRouter => "next-pages-router",
            Self::Nuxt => "nuxt",
        }
    }

    #[must_use]
    pub fn extract(self, html: &str) -> Extraction {
        match self {
            Self::Inertia => inertia::extract(html),
            Self::Livewire => livewire::extract(html),
            Self::NextPagesRouter => next_pages_router::extract(html),
            Self::Nuxt => nuxt::extract(html),
        }
    }
}
