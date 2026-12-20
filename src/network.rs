//! US OLED55/65 B6P, C6P and E6P, LH570/5700 (MFL69272417, PDF pp.29–32). LG Safety and Reference MFL69383602,
//! External Control Device Setup pp.13–16 (2016). This is a line protocol,
//! independent of the Set ID serial frames. Use a Telnet session that handles
//! option negotiation and maps a submitted line to Enter. Do not send RS-232
//! packets to this port. LG advises disabling IP Control when unused.
use crate::{Error, Result};

/// Telnet service in Network IP Control, section p.13.
pub const TELNET_PORT: u16 = 9761;

macro_rules! choices{
    ($page:literal $name:ident {$($variant:ident=$word:literal),+})=>{
        #[doc=concat!("LG OLED B6P/C6P/E6P MFL69383602, Network IP Control p.",stringify!($page),".")]
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        pub enum $name{$($variant),+}
        impl $name{
            /// Exact LG command argument.
            pub fn token(self)->&'static str{match self{$(Self::$variant=>$word),+}}
        }
    }
}
choices!(14 Aspect{Normal="4by3",Wide="16by9",Original="setbyoriginal"});
choices!(14 Screen{Blank="screenmuteon",Video="videomuteon",Visible="allmuteoff"});
choices!(14 Energy{ScreenOff="screenoff",Maximum="maximum",Medium="medium",Minimum="minimum",Off="off"});
choices!(15 Input{Dtv="dtv",Atv="atv",CableDtv="cadtv",CableTv="catv",Av="avav1",Component="component1",Hdmi1="hdmi1",Hdmi2="hdmi2",Hdmi3="hdmi3"});
choices!(15 Order{RightFirst="righttoleft",LeftFirst="lefttoright"});
choices!(15 Layout{TopBottom="topandbottom",SideBySide="sidebyside",Checkerboard="checkboard",Sequential="framesequential",Columns="columninterleaving",Rows="rowinterleaving"});
choices!(15 Key{
 Exit="exit",ChannelUp="channelup",ChannelDown="channeldown",VolumeUp="volumeup",VolumeDown="volumedown",Right="arrowright",Left="arrowleft",Mute="volumemute",Input="deviceinput",Sleep="sleepreserve",Live="livetv",Previous="previouschannel",Favorite="favoritechannel",Text="teletext",TextOption="teletextoption",Back="returnback",AvMode="avmode",Subtitle="captionsubtitle",Up="arrowup",Down="arrowdown",MyApp="myapp",Settings="settingmenu",Ok="ok",Quick="quickmenu",Video="videomode",Audio="audiomode",List="channellist",Blue="bluebutton",Yellow="yellowbutton",Green="greenbutton",Red="redbutton",Aspect="aspectratio",Description="audiodescription",ProgramOrder="programmorder",Guide="userguide",Home="smarthome",Link="simplelink",Forward="fastforward",Rewind="rewind",Info="programminfo",ProgramGuide="programguide",Play="play",Slow="slowplay",Soccer="soccerscreen",Record="record",ThreeD="3d",Auto="autoconfig",App="app",Brightness="screenbright",Zero="number0",One="number1",Two="number2",Three="number3",Four="number4",Five="number5",Six="number6",Seven="number7",Eight="number8",Nine="number9"
});

fn level(v: u8, max: u8) -> Result<u8> {
    if v > max {
        return Err(Error::InvalidLevel);
    }
    Ok(v)
}
fn toggle(state: bool) -> &'static str {
    if state { "on" } else { "off" }
}

macro_rules! commands {
    ($($page:literal $variant:ident $(($($arg:ident:$ty:ty),+))? => $expr:expr, $example:expr, $line:literal;)*)=>{
        /// Commands in LG Network IP Control. A successful reply contains no data.
        #[derive(Clone,Copy,Debug)]
        #[non_exhaustive]
        pub enum Command{
            $(#[doc=concat!("LG OLED B6P/C6P/E6P MFL69383602, Network IP Control p.",stringify!($page),". Example: `",$line,"`.")]
            $variant $(($($ty),+))?),*
        }
        impl Command{
            /// Text for a Telnet line writer. The session supplies the line ending.
            pub fn line(self)->Result<String>{
                Ok(match self{$(Self::$variant $(($($arg),+))? => $expr),*})
            }
            /// Submit one line over a caller-provided Telnet session.
            pub fn execute(self,session:&mut impl Session)->Result<()>{
                match session.submit(&self.line()?)?.as_str(){
                    "OK"=>Ok(()),"NG"=>Err(Error::NegativeAck),_=>Err(Error::InvalidReply)
                }
            }
        }
        #[cfg(test)]
        mod tests {
            use super::*;
            use Command::*;
            struct Fake(&'static str,&'static str);
            impl Session for Fake{
                fn submit(&mut self,line:&str)->std::io::Result<String>{
                    assert_eq!(line,self.0); Ok(self.1.into())
                }
            }
            // Examples and page references in the table below.
            #[test]
            fn network_vectors(){
                $($example.execute(&mut Fake($line,"OK")).unwrap();
                assert!(matches!($example.execute(&mut Fake($line,"NG")),Err(Error::NegativeAck)));)*
                assert!(Equalizer(0,1).line().is_err());
                assert!(Sharpness(51).line().is_err());
                assert!(matches!(PowerOff.execute(&mut Fake("POWER off","?")),Err(Error::InvalidReply)));
            }
        }
    }
}
/// Telnet adapter for MFL69383602 p.13. Submit one command and return one
/// response line without its line ending. The caller manages login and quit.
pub trait Session {
    fn submit(&mut self, line: &str) -> std::io::Result<String>;
}
commands! {
14 PowerOff=>"POWER off".into(),PowerOff,"POWER off";
14 Ratio(v:Aspect)=>format!("ASPECT_RATIO {}",v.token()),Ratio(Aspect::Normal),"ASPECT_RATIO 4by3";
14 ScreenMute(v:Screen)=>format!("SCREEN_MUTE {}",v.token()),ScreenMute(Screen::Blank),"SCREEN_MUTE screenmuteon";
14 AudioMute(v:bool)=>format!("VOLUME_MUTE {}",toggle(v)),AudioMute(true),"VOLUME_MUTE on";
14 Volume(v:u8)=>format!("VOLUME_CONTROL {}",level(v,100)?),Volume(15),"VOLUME_CONTROL 15";
14 Contrast(v:u8)=>format!("PICTURE_CONTRAST {}",level(v,100)?),Contrast(50),"PICTURE_CONTRAST 50";
14 Brightness(v:u8)=>format!("PICTURE_BRIGHTNESS {}",level(v,100)?),Brightness(50),"PICTURE_BRIGHTNESS 50";
14 Color(v:u8)=>format!("PICTURE_COLOUR {}",level(v,100)?),Color(50),"PICTURE_COLOUR 50";
14 Tint(v:u8)=>format!("PICTURE_TINT {}",level(v,100)?),Tint(50),"PICTURE_TINT 50";
14 Sharpness(v:u8)=>format!("PICTURE_SHARPNESS {}",level(v,50)?),Sharpness(25),"PICTURE_SHARPNESS 25";
14 Osd(v:bool)=>format!("OSD_SELECT {}",toggle(v)),Osd(true),"OSD_SELECT on";
14 Lock(v:bool)=>format!("REMOTECONTROLER_LOCK {}",toggle(v)),Lock(true),"REMOTECONTROLER_LOCK on";
14 Balance(v:u8)=>format!("AUDIO_BALANCE {}",level(v,100)?),Balance(50),"AUDIO_BALANCE 50";
14 Temperature(v:u8)=>format!("PICTURE_COLOUR_TEMPERATURE {}",level(v,100)?),Temperature(50),"PICTURE_COLOUR_TEMPERATURE 50";
14 Equalizer(band:u8,step:u8)=>{if band==0{return Err(Error::InvalidField("band"))}format!("AUDIO_EQUALIZER {} {}",level(band,5)?,level(step,20)?)},Equalizer(2,10),"AUDIO_EQUALIZER 2 10";
14 Saving(v:Energy)=>format!("ENERGY_SAVING {}",v.token()),Saving(Energy::ScreenOff),"ENERGY_SAVING screenoff";
14 Analog(channel:u16,cable:bool)=>format!("CHANNEL_SETTING_ATSC_ATV {channel} {}",if cable{"cable"}else{"antenna"}),Analog(11,false),"CHANNEL_SETTING_ATSC_ATV 11 antenna";
14 CableMajor(channel:u16)=>format!("CHANNEL_SETTING_ATSC_DTV {channel} cablemaj"),CableMajor(11),"CHANNEL_SETTING_ATSC_DTV 11 cablemaj";
14 Digital(major:u16,minor:u16,cable:bool)=>format!("CHANNEL_SETTING_ATSC_DTV {major} {minor} {}",if cable{"cablenotphy"}else{"antennanotphy"}),Digital(10,2,false),"CHANNEL_SETTING_ATSC_DTV 10 2 antennanotphy";
14 ChannelAdd(add:bool)=>format!("CHANNEL_ADD_DELETE {}",if add{"add"}else{"delete"}),ChannelAdd(true),"CHANNEL_ADD_DELETE add";
15 Press(key:Key)=>format!("KEY_ACTION {}",key.token()),Press(Key::Ok),"KEY_ACTION ok";
15 Backlight(v:u8)=>format!("PICTURE_BACKLIGHT {}",level(v,100)?),Backlight(50),"PICTURE_BACKLIGHT 50";
15 Select(v:Input)=>format!("INPUT_SELECT {}",v.token()),Select(Input::Dtv),"INPUT_SELECT dtv";
15 ThreeDOff=>"PICTURE_3D off".into(),ThreeDOff,"PICTURE_3D off";
15 ToTwoD=>"PICTURE_3D 3dto2d".into(),ToTwoD,"PICTURE_3D 3dto2d";
15 ToThreeD(order:Order,v:u8)=>format!("PICTURE_3D 2dto3d {} {}",order.token(),level(v,20)?),ToThreeD(Order::RightFirst,10),"PICTURE_3D 2dto3d righttoleft 10";
15 ThreeD(layout:Layout,order:Order,v:u8)=>format!("PICTURE_3D on {} {} {}",layout.token(),order.token(),level(v,20)?),ThreeD(Layout::TopBottom,Order::RightFirst,0),"PICTURE_3D on topandbottom righttoleft 0";
16 PictureCorrection(v:bool)=>format!("PICTURE_3D_EXTENSION picturecorrection {}",u8::from(v)),PictureCorrection(false),"PICTURE_3D_EXTENSION picturecorrection 0";
16 ColorCorrection(v:bool)=>format!("PICTURE_3D_EXTENSION colorcorrection {}",u8::from(v)),ColorCorrection(true),"PICTURE_3D_EXTENSION colorcorrection 1";
16 Sound(v:bool)=>format!("PICTURE_3D_EXTENSION sound {}",u8::from(v)),Sound(true),"PICTURE_3D_EXTENSION sound 1";
16 Normal(v:bool)=>format!("PICTURE_3D_EXTENSION normal {}",u8::from(v)),Normal(false),"PICTURE_3D_EXTENSION normal 0";
16 Depth(v:u8)=>format!("PICTURE_3D_EXTENSION depth {}",level(v,20)?),Depth(0),"PICTURE_3D_EXTENSION depth 0";
16 Viewpoint(v:u8)=>format!("PICTURE_3D_EXTENSION viewpoint {}",level(v,20)?),Viewpoint(0),"PICTURE_3D_EXTENSION viewpoint 0";
16 Genre(v:u8)=>format!("PICTURE_3D_EXTENSION genre {}",level(v,5)?),Genre(2),"PICTURE_3D_EXTENSION genre 2";
}
