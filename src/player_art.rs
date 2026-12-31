//! Offline player artwork. A character owns preferences, never a copy of the built-in art.
use crate::{App, companions::{banner,rows,val}, store::Result};
use iced::widget::image::Handle;
use serde_json::{json,Value};
use std::cell::RefCell;

pub const RACES:[&str;10]=["Argonian","Breton","Dark Elf","High Elf","Imperial","Khajiit","Nord","Orc","Redguard","Wood Elf"];
pub const LOOKS:[&str;2]=["Male","Female"];
pub const ARMOR:[&str;3]=["Light","Medium","Heavy"];
pub const WEAPONS:[&str;8]=["Ice staff","Fire staff","Lightning staff","Restoration staff","Bow","Dual wield","Sword and shield","Two-handed"];
pub const AUTO:&str="Follow build";
pub const MODES:[&str;3]=["Illustration","Custom","Minimal"];

#[derive(Clone,Debug)]
pub enum Action{
    Feature(String), Edit(String), Set(&'static str,String), Import, Crop(usize,u16),
    Remove, Cancel, Save,
}

#[derive(Default)]
pub struct State {
    pub selected:String,
    pub draft:Option<(String,Value)>,
    artwork:RefCell<Option<(usize,Handle)>>,
    custom:banner::Cache,
}

fn index(options:&[&str],name:&str)->Option<usize>{
    options.iter().position(|x|x.eq_ignore_ascii_case(name.trim()))
}

fn race(name:&str)->Option<usize>{
    index(&RACES,name).or_else(||match name.trim().to_ascii_lowercase().as_str(){
        "dunmer"=>Some(2),"altmer"=>Some(3),"orsimer"=>Some(7),"bosmer"=>Some(9),_=>None
    })
}

pub fn weapon(b:&Value)->Option<usize>{
    let main=&b["weapons"][0];
    let first=[val(main,"type"),val(main,"weapon"),val(b,"weapon")].into_iter().find(|x|!x.trim().is_empty())?;
    let secondary=val(&main["offHand"],"type").trim().to_ascii_lowercase();
    let melee=|x:&str|matches!(x,"sword"|"axe"|"mace"|"dagger");
    match first.trim().to_ascii_lowercase().as_str(){
        "frost staff"=>Some(0), "inferno staff"=>Some(1),
        "dual-wield"=>Some(5), "sword & shield"=>Some(6),
        "greatsword"|"battle axe"|"battleaxe"|"maul"=>Some(7),
        "shield" if melee(&secondary)=>Some(6),
        m if melee(m) && secondary=="shield"=>Some(6),
        m if melee(m) && melee(&secondary)=>Some(5),
        _=>index(&WEAPONS,first),
    }
}

pub fn armor(b:&Value)->Option<usize>{
    let mut counts=[0u8;3];
    for slot in rows(b,"armor").iter().take(7){
        if let Some(i)=index(&ARMOR,val(slot,"weight")){
            counts[i]+=1;
        }
    }
    let max=*counts.iter().max()?;
    // A tie uses the first equipped piece among the tied weights.
    rows(b,"armor").iter().take(7).filter_map(|s|index(&ARMOR,val(s,"weight"))).find(|&i|counts[i]==max)
}

pub fn defaults(c:&Value)->Value{
    let mut v=c["playerBanner"].clone();
    if !v.is_object(){v=json!({})}
    if v["race"].is_null(){
        if let Some(i)=race(val(c,"race")){v["race"]=json!(RACES[i])}
    }
    if v["look"].is_null(){
        let i=index(&LOOKS,val(c,"gender")).or_else(||index(&LOOKS,val(c,"sex"))).unwrap_or(0);
        v["look"]=json!(LOOKS[i]);
    }
    if v["bannerMode"].is_null(){v["bannerMode"]=json!("Illustration")}
    v
}

pub fn selection(v:&Value,b:&Value)->Option<(usize,usize,usize,usize)>{
    let r=race(val(v,"race"))?;
    let look=index(&LOOKS,val(v,"look")).unwrap_or(0);
    let w=index(&WEAPONS,val(v,"weapon")).or_else(||weapon(b)).unwrap_or(6);
    let weight=index(&ARMOR,val(v,"armor")).or_else(||armor(b)).unwrap_or(match w{
        0..=3=>0,4|5=>1,_=>2,
    });
    Some((r,look,weight,w))
}

// Each WebP holds a two-column, four-row set. Decode only the selected set
// and keep only the displayed frame. The left extension gives text room
// without chopping off the helmet, staff tip or bow.
type Sheet = &'static [u8];
include!("player_sheets.rs");

fn render(sheet:&Sheet,w:usize)->Option<Handle>{
    let atlas=image::load_from_memory(sheet).ok()?;
    let (tw,th)=(atlas.width()/2,atlas.height()/4);
    let xs=[0,tw,tw*2];
    let ys=[0,th,2*th,3*th,4*th];
    let (col,row)=(w%2,w/2);
    let (x,y)=(xs[col]+4,ys[row]+4);
    let (width,height)=(xs[col+1].checked_sub(x+4)?,ys[row+1].checked_sub(y+4)?);
    if width==0 || height==0{return None}
    let tile=atlas.crop_imm(x,y,width,height).into_rgba8();
    let full=(height*14/5).max(width);
    let left=full-width;
    let frame=image::RgbaImage::from_fn(full,height,|i,j|{
        let px=tile.get_pixel(i.saturating_sub(left),j);
        let a=((i as f32-left as f32)/(full as f32*0.29)).clamp(0.,1.);
        let f=a*a*(3.-2.*a);
        let blend=|k:usize,base:f32| (base+(px[k] as f32-base)*f) as u8;
        image::Rgba([blend(0,10.),blend(1,18.),blend(2,15.),255])
    });
    Some(Handle::from_rgba(full,height,frame.into_raw()))
}

impl State {
    pub fn get(&self,v:&Value,b:&Value)->Option<Handle>{
        match val(v,"bannerMode"){
            "Minimal"=>return None,
            "Custom"=>return self.custom.get(v),
            _=>{}
        }
        let (r,look,weight,w)=selection(v,b)?;
        let sheet=(r*2+look)*3+weight;
        let key=sheet*8+w;
        let mut cache=self.artwork.borrow_mut();
        if let Some((id,h))=cache.as_ref(){
            if *id==key{return Some(h.clone())}
        }
        let h=render(&SHEETS[sheet],w)?;
        *cache=Some((key,h.clone()));
        Some(h)
    }
}

impl App {
    pub fn player_art_update(&mut self,a:Action)->Result<()>{
        use Action::*;
        if !self.store.native || self.store.blocked || self.page!=16{return Ok(())}
        self.store.notice.clear();
        let state=&mut self.player_art;
        match a {
            Feature(id) if state.draft.is_none()=>state.selected=id,
            Feature(_)=>{},
            Edit(id)=>{
                let c=self.reference.rows("characters").iter().find(|c|c["id"]==id).ok_or("Choose a character first.")?;
                let settings=defaults(c);
                state.draft=Some((id,settings));
            }
            Cancel=>state.draft=None,
            Save=>{
                let (id,v)=state.draft.as_ref().ok_or("Open banner settings first.")?;
                match val(v,"bannerMode"){
                    "Illustration" if race(val(v,"race")).is_none()=>return Err("Choose a race for the illustration.".into()),
                    "Custom" if state.custom.get(v).is_none()=>return Err("Choose a readable screenshot first.".into()),
                    _=>{}
                }
                let mut d=self.reference.data.clone();
                let c=d["characters"].as_array_mut().and_then(|cs|cs.iter_mut().find(|c|c["id"]==id.as_str()))
                    .ok_or("The character is no longer available.")?;
                c["playerBanner"]=v.clone();
                self.store.commit(&mut self.reference,d)?;
                state.draft=None;
            }
            other=>{
                let (_,v)=state.draft.as_mut().ok_or("Open banner settings first.")?;
                match other{
                    Set(k,x)=>v[k]=json!(x),
                    Crop(i,n) if i<3=>v[banner::CROP[i]]=json!(n),
                    Import=>{
                        if let Some(path)=rfd::FileDialog::new().add_filter("Player banner",&["jpg","jpeg","png","webp"]).pick_file(){
                            let data=crate::data::bounded(&path,25<<20).map_err(|e|e.to_string())?;
                            v["bannerJpeg"]=json!(banner::import(&data)?);
                            v["bannerMode"]=json!("Custom");
                            for key in banner::CROP{v[key]=Value::Null}
                        }
                    }
                    Remove=>{
                        v["bannerJpeg"]=Value::Null;
                        v["bannerMode"]=json!("Minimal");
                        state.custom=Default::default();
                    }
                    _=>{}
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn every_player_banner_has_a_distinct_decodable_frame(){
        use std::{collections::HashSet,hash::{Hash,Hasher,DefaultHasher}};
        let mut images=HashSet::new();
        for (r,race) in RACES.iter().enumerate(){
            for (g,look) in LOOKS.iter().enumerate(){
                for (a,armor) in ARMOR.iter().enumerate(){
                    let src=SHEETS[(r*2+g)*3+a];
                    let atlas=image::load_from_memory(src).unwrap().into_rgb8();
                    assert_eq!((atlas.width(),atlas.height()),(1248,1248));
                    for (w,weapon) in WEAPONS.iter().enumerate(){
                        let v=json!({"race":race,"look":look,"armor":armor,"weapon":weapon});
                        assert_eq!(selection(&v,&Value::Null),Some((r,g,a,w)));
                        let mut hash=DefaultHasher::new();
                        let x=(w%2)*624*3;
                        for row in atlas.as_raw().chunks_exact(1248*3).skip(w/2*312).take(312){
                            row[x..x+624*3].hash(&mut hash);
                        }
                        assert!(images.insert(hash.finish()),"{race} {look} {armor} {weapon}");
                    }
                }
            }
        }
        assert_eq!(images.len(),480);
    }

    #[test]
    fn bar_one_and_equipped_armor_are_independent(){
        let mut b=json!({"weapons":[{"type":"Frost Staff"},{"type":"Bow"}],
            "armor":[{"weight":"Heavy"},{"weight":"Light"},{"weight":"Light"}]});
        let v=json!({"race":"Argonian","look":"Female"});
        assert_eq!(selection(&v,&b),Some((0,1,0,0)));
        b["weapons"][0]=json!({"type":"Axe","offHand":{"type":"Shield"}});
        assert_eq!(weapon(&b),Some(6));
        b["weapons"][0]["offHand"]["type"]=json!("Dagger");
        assert_eq!(weapon(&b),Some(5));
        b["armor"][2]["weight"]=json!("Medium");
        assert_eq!(armor(&b),Some(2));
        assert_eq!(weapon(&json!({"weapon":"Maul"})),Some(7));
        assert_eq!(selection(&json!({"race":"Dunmer","armor":"Medium","weapon":"Bow"}),&b),Some((2,0,1,4)));
        assert_eq!(selection(&defaults(&json!({"name":"Dabs"})),&b),None);
    }
}
