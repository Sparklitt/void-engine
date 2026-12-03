/// Cells the data stack and the return stack each hold; one more is a typed overflow, not a host allocation.
pub(crate) const STACK_CELLS: usize = 65_536;

/// Bytes of data space a program may use (variables, `allot`, strings): far above any program we ship.
pub(crate) const MEMORY_BYTES: usize = 1 << 20;

/// Bytes in a cell, as in gforth on amd64.
pub(crate) const CELL_BYTES: usize = 8;
