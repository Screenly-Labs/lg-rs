//! Choose the family matching the manual. A field is a hexadecimal wire
//! value unless the command says otherwise. Validation happens before I/O.
//! The source page and the test fixture for each record live together.
use crate::{
    Error, Result,
    protocol::{Request, byte},
};

fn unpack<const N: usize>(s: &str) -> Result<[u8; N]> {
    if s.len() != 2 * N {
        return Err(Error::InvalidReply);
    }
    let mut out = [0; N];
    for (i, v) in out.iter_mut().enumerate() {
        *v = byte(&s[2 * i..2 * i + 2])?;
    }
    Ok(out)
}
fn pack(data: &[u8], sep: &str) -> String {
    data.iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(sep)
}
/// Default for profiles that define their framing by hand. `framing!`
/// shadows it per profile.
#[allow(dead_code)]
const COMMAND_ECHO: bool = false;
macro_rules! framing {
    ($baud:literal,$ng:literal,$omit:pat,$zero:pat $(, echo = $echo:literal)?) => {
        /// Baud rate from this model’s communication parameters.
        pub const BAUD: u32 = $baud;
        const UNSUPPORTED: bool = $ng;
        /// The manual states that the display echoes each command before the ACK.
        #[allow(dead_code)]
        const COMMAND_ECHO: bool = false $(|| $echo)?;
        fn omit_address(op: &str) -> bool {
            matches!(op, $omit)
        }
        fn fixed_address(op: &str) -> bool {
            matches!(op, $zero)
        }
    };
}
macro_rules! writer {
    (ro) => {};
    ($mode:ident) => {
        /// Validate the fields and prepare a write. The display must echo the value.
        pub fn write(self) -> Result<Request<Self>> {
            self.validate()?;
            let mut data = self.data();
            if Self::CODE.len() == 1 {
                data = format!("{:X}", byte(&data)?);
            }
            Ok(Request::new(Self::CODE, data, Self::parse, true, MAX_ID)
                .profile(
                    BAUD,
                    UNSUPPORTED,
                    omit_address(Self::CODE),
                    fixed_address(Self::CODE),
                )
                .command_echo(COMMAND_ECHO))
        }
    };
}
macro_rules! reader {
    (wo,$query:literal) => {};
    ($mode:ident,$query:literal) => {
        /// Prepare a status query. Availability depends on the display and input.
        pub fn read() -> Request<Self> {
            Request::new(Self::CODE, $query.into(), Self::parse, false, MAX_ID)
                .profile(
                    BAUD,
                    UNSUPPORTED,
                    omit_address(Self::CODE),
                    fixed_address(Self::CODE),
                )
                .command_echo(COMMAND_ECHO)
        }
    };
}
// Record format: manual page, access, type, command, query, fields, write or
// read-response fixture. Ranges are checked both before a write and on reply.
macro_rules! records {
    ($($page:literal $mode:ident $name:ident $code:literal $query:literal
       {$($field:ident : $range:pat),+} $sample:literal $(where $valid:expr)?;)*)=>{
    /// Fixed-field operations in this profile. A listing describes the manual,
    /// not the capabilities of a connected unit.
    pub const RECORDS:&[(&str,&str,u16)]=&[$((stringify!($name),$code,$page)),*];
    $(
        #[doc=concat!(stringify!($name)," (", $code, "). ",source!(),", p. ",stringify!($page),".")]
        #[derive(Debug,Clone,Copy,PartialEq,Eq)]
        pub struct $name {
            $(#[doc=concat!("Allowed values: `",stringify!($range),"`.")]
              pub $field:u8),+
        }
        impl $name{
            /// Operation and optional selector.
            pub const CODE:&'static str=$code;
            fn validate(&self)->Result<()>{
                $(if !matches!(self.$field,$range){return Err(Error::InvalidField(stringify!($field)))})+
                $(if !($valid)(self){return Err(Error::InvalidField(stringify!($name)))})?
                Ok(())
            }
            pub(super) fn parse(s:&str)->Result<Self>{
                let padded;
                let s=if Self::CODE.len()==1 && s.len()==1 {padded=format!("0{s}");&padded}else{s};
                let [$($field),+]=unpack(s)?;
                let v=Self{$($field),+};
                v.validate().map_err(|_|Error::InvalidReply)?;
                Ok(v)
            }
            #[allow(dead_code)]
            fn data(&self)->String{pack(&[$(self.$field),+]," ")}
            writer!($mode);
            reader!($mode,$query);
        }
    )*
    #[cfg(test)]
    mod vectors {
        use super::*;
        $(
        // The citation for this table-derived fixture is the record's page.
        #[test]
        #[allow(non_snake_case)]
        fn $name(){

            let [$($field),+]=unpack(&$sample.replace(' ',"")).unwrap();
            let value=$name{$($field),+};
            let (op,sel)=$code.split_once(' ').unwrap_or(($code,""));
            let prefix=if sel.is_empty(){String::new()}else{format!("{sel} ")};
            let ack=if op.len()==1{format!("1:OKx{}x",$sample.trim_start_matches('0'))}
              else{
                let address=if omit_address(op){""}else if fixed_address(op){"00 "}else{"01 "};
                format!("{} {address}OK{}{}x",&op[1..],sel,$sample.replace(' ',""))
              };
            check_write!($mode,value,op,prefix,$sample,ack);
            check_read!($mode,$name,value,op,prefix,$query,ack);
            assert!($name::parse("!").is_err());
        })*
    }
    }
}
#[cfg(test)]
macro_rules! check_write {
    (ro,$($t:tt)*) => {};
    ($mode:ident,$value:ident,$op:ident,$prefix:ident,$sample:literal,$ack:ident) => {
        let req = $value.write().unwrap();
        let expected = if $op.len() == 1 {
            format!("{} 1 {}\r", $op, $sample.trim_start_matches('0'))
        } else {
            format!("{} 01 {}{}\r", $op, $prefix, $sample)
        };
        assert_eq!(req.encode(1).unwrap(), expected.as_bytes());
        assert_eq!(req.decode(1, $ack.as_bytes()).unwrap(), $value);
    };
}
#[cfg(test)]
macro_rules! check_read {
    (wo,$($t:tt)*) => {};
    ($mode:ident,$name:ident,$value:ident,$op:ident,$prefix:ident,$query:literal,$ack:ident) => {
        let req = $name::read();
        let id = if $op.len() == 1 { "1" } else { "01" };
        assert_eq!(
            req.encode(1).unwrap(),
            format!("{} {} {}{}\r", $op, id, $prefix, $query).as_bytes()
        );
        assert_eq!(req.decode(1, $ack.as_bytes()).unwrap(), $value);
    };
}
pub mod an110;
pub mod au810;
pub mod bf60;
pub mod bg630;
pub mod bs254;
pub mod bx220;
pub mod bx286;
pub mod bx327;
pub mod bx401c;
pub mod bx403b;
pub mod bx501b;
pub mod cf3dat;
pub mod dvr;
pub mod dx540;
pub mod dx630;
pub mod early_tv;
pub mod lb;
pub mod lc2d;
pub mod lc7d;
pub mod ld420;
pub mod led;
pub mod lg60;
pub mod lg90;
pub mod lh20;
pub mod lh90;
pub mod lx9500;
/// US LCD models in [LG Owner’s Manual SAC34134203](https://gscs-b2c.lge.com/open/downloadFile?fileId=lCrXkrrQDYpdxMYBbnQmQ).
/// PDF pp.183–189 repeat the LX9500 IR codes and serial commands (pp.181–187).
/// Excludes plasma-only ISM. Use only the inputs present on the specific TV.
pub use lx9500 as lx6500;
pub mod mu42;
pub mod mu60;
pub mod mw71;
pub mod oled;
pub mod plasma;
pub mod pm1m;
pub mod pw1000;
pub mod px;
pub mod px10;
pub mod pz61;
pub mod rdjt90;
pub mod signage;
pub mod six;
pub mod six_early;
pub mod tv;
pub mod wp600;

mod variable;
pub use variable::{Delete, IpMode, Slot, WiredNetwork};
pub mod bd430;
pub mod be320;
pub mod bu50rg;
pub mod commercial_tv;
pub mod lk;
pub mod ln;
pub mod ln766;
pub mod ls75;
pub mod lt;
pub mod lt_tlt;
pub mod lv35;
pub mod lw;
pub mod m3204;
pub mod m3800;
pub mod m4210c;
pub mod m4210n;
pub mod m4212c;
pub mod m4214;
pub mod m4224;
pub mod rlja20;
pub mod se3;
pub mod signage_update;
pub mod sm5;
pub mod uh;
pub mod uh5f;
pub mod un;
pub mod un560_tlt;
pub mod ur;
pub mod ur770;
pub mod us770;
pub mod ut;
pub mod ut770_tlt;
pub mod vl10;
pub mod webos2;
pub mod webos3;
pub mod ws;
pub mod ws10;
pub mod wv;
pub mod wv30;
pub mod wv50;
