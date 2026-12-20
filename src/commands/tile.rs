// Column/row nibble packing for dd, included by signage profiles.
impl TileMode {
    /// Pack column and row nibbles. See the Tile Mode (dd) command.
    pub fn grid(columns: u8, rows: u8) -> Result<Self> {
        if columns > 15 || rows > 15 {
            return Err(Error::InvalidField("tile grid"));
        }
        Ok(Self {
            columns_rows: columns << 4 | rows,
        })
    }
}
