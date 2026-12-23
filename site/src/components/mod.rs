//! The one component the sites need that has no counterpart in the Mzizi registry yet, in a module
//! of its own with its contract, so it can go upstream unchanged (see `site/README.md`).
//! The page frame (skip link, header, sidebar, footer, mineral strip) is Mzizi's docs shell, and
//! the status badge is `mzizi-roots`' `Badge`.

pub mod copy_control;
