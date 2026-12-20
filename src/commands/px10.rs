//! [LG plasma TV owner’s manual, RU-42PX10/11/20 and RU-50PX10/11/20](https://archive.org/download/manualsonline-id-3f0f729b-5ed6-48b8-b090-8d3d08179c96/3f0f729b-5ed6-48b8-b090-8d3d08179c96.pdf).
//! Pages 34–38 and the key table on p.40 list the `pz61` command set,
//! except that the Double Window picture size stops at 14.
pub use super::pz61::{
    Abnormal, Aspect, AudioEnabled, AutoConfigure, Balance, Bass, Blue, Brightness, Channel,
    ChannelAdd, Color, ColorTemperature, Contrast, Green, Input, Ism, Key, LowPower, OrbiterPixels,
    OrbiterTime, Osd, Pip, PipInput, PipPosition, Power, Red, RemoteLock, ScreenMute, Sharpness,
    SplitZoom, Tint, Treble, Volume,
};
use super::*;
const MAX_ID: u16 = 99;
macro_rules! source {
    () => {
        "LG plasma TV owner’s manual, RU-42PX10/11/20 and RU-50PX10/11/20"
    };
}
framing!(9600, true, "", "");
records! {
    38 rw PictureSize "jt" "FF" { value: 0x00..=0x14 } "14";
}
