mod base;
mod param;
mod composite;

use std::collections::HashMap;

use base::*;
use composite::*;
use param::*;

use crate::raw::{RawProperty};
use crate::{lookup, type_of};


macro_rules! make_rust_type {
    (
        $rust_type:ident, 
        $value_type:ty,
        {
            $($param:ident ),* 
        }
    ) => {
        #[derive(Debug)]
        pub struct $rust_type {
            inner: $value_type,
            $(
                $param: Option<type_of!($param)>,
            )*
            params: HashMap<String, String>
        }
        impl From<&RawProperty> for $rust_type {
            fn from( raw: &RawProperty ) -> Self {
                let params = raw.params.clone();
                Self {
                    inner: raw.value.parse().unwrap(),
                    $(
                        $param: params.get(lookup!($param)).and_then(|x| x.parse().ok()),
                    )*
                    params: params.clone()
                }
            }
        }
    };
}


macro_rules! make_contact {
    ( 
        $(
            { 
                $vcard_property:ident,
                $rust_property:ident,
                $rust_type:ident,
                $value_type:ty,
                {
                    $($param:ident ),*
                }
            } 
        ),* 
    ) => {
        $(
            make_rust_type!(
                $rust_type,
                $value_type,
                {
                    $(
                        $param
                    ),*
                }
            );
        )*

        #[derive(Debug)]
        pub struct Contact {
            $(
                pub $rust_property: Option<$rust_type>,
            )*
        }
        impl From<HashMap<String, RawProperty>> for Contact {
            fn from( properties: HashMap<String, RawProperty> ) -> Self {
                Contact {
                    $(
                        $rust_property: properties.get(stringify!($vcard_property))
                            .and_then(|x| Some(x.into()) ),
                    )*
                }
            }
        }
    };
}


make_contact!(
    {  SOURCE, source, Source, URI, {  value, pid, pref, altid, media_type } },
    {  KIND, kind, Kind, Text, {  value } },
    {  XML, xml, Xml, Text, {  value, altid } },
    {  FN, fn_, FN, Text, {  value, type_, language, altid, pid, pref } },
    {  N, n, N, Name, {  value, sort_as, language, altid } },
    {  NICKNAME, nickname, Nickname, TextList, {  value, type_, language, altid, pid, pref  } },
    {  PHOTO, photo, Photo, URI, {  value, altid, type_, media_type, pref } },
    {  GENDER, gender, Gender, Text, {  value } },
    {  ADR, adr, Adr, Address, {  value, language, geo, tz, altid, pref, type_ } },
    {  TEL, tel, Tel, Text, {  value, type_, media_type, pid, pref, altid  } },
    {  EMAIL, email, Email, Text, {  value, type_, pid, pref, altid } },
    {  IMPP, impp, Impp, URI, {  value, pid, pref, type_, media_type, altid } },
    {  LANG, lang, Lang, Language, {  pid, pref, altid, type_ } },
    {  TZ, tz, Tz, Timezone, {  value, altid, pid, pref, type_, media_type } },
    {  GEO, geo, Geo, URI, {  value, pid, pref, type_, media_type, altid } },
    {  TITLE, title, Title, Text, {  value, language, pid, pref, altid, type_ } },
    {  ROLE, role, Role, Text, {  language, pid, pref, type_, altid } },
    {  LOGO, logo, Logo, URI, {  value, language, pid, pref, type_, media_type, altid } },
    {  ORG, org, Org, Text, {   value, sort_as, language, pid, pref, altid, type_ } },
    {  MEMBER, member, Member, URI, {  value, pid, pref, altid, media_type } },
    {  RELATED, related, Related, Text, {  value, media_type, language, type_ } },
    {  NOTE, note, Note, Text, {  value, language, pid, pref, type_, altid } },
    {  PRODID, prodid, ProdID, Text, {  value } },
    {  SOUND, sound, Sound, URI, {  value, language, pid, pref, type_, media_type, altid } },
    {  UID, uid, Uid, Text, {  value } },
    {  URL, url, Url, URI, {  pid, pref, type_, media_type, altid  } },
    {  KEY, key, Key, Text, {  value, media_type, altid, pid, pref, type_  } },
    {  FBURL, fburl, Fburl, URI, {  value, pid, pref, type_, media_type, altid } },
    {  CALADRURI, caladruri, CalAdrUri, URI, {  value, pid, pref, type_, media_type, altid } },
    {  CALURI, caluri, Caluri, URI, {  value, pid, pref, type_, media_type, altid } },
    {  BEGIN, begin, Begin, Text, { value } },
    {  END, end, End, Text, { value } },
    {  VERSION, version, Version, Text, { value } }
);

impl Contact {
    pub fn is_valid(&self) -> bool {
        matches!(
            (&self.begin, &self.end, &self.version),
            (
                Some(Begin { inner: begin, .. }),
                Some(End { inner: end, .. }),
                Some(Version { inner: version, .. }),
            )
            if begin == "VCARD"
                && end == "VCARD"
                && version == "4.0"
        )   
    }
}
    // { CLINTPIDMAP, clintpidmap, ClintPidMap, Text  {  } },
    // { VERSION, version, Version, Text {  } },