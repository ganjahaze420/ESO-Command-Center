// Let the ordinary Iced controls handle pointer events, theming and layout.
// Tab focus invokes exactly the same message as a click, including confirmation flows.
use iced::{
    advanced::{layout,mouse,renderer,widget::{operation::Focusable,tree,Operation,Tree},Clipboard,Layout,Renderer as _,Shell,Widget},
    event,keyboard::{Event as KeyEvent,Key,key::Named},widget::{button as btn,Button,Checkbox},
    Border,Element,Event,Length,Padding,Rectangle,Renderer,Size,Theme,
};

#[derive(Default)]
struct Focus(bool);
impl Focusable for Focus {
    fn is_focused(&self)->bool{self.0}
    fn focus(&mut self){self.0=true}
    fn unfocus(&mut self){self.0=false}
}
pub(crate) struct Control<W,M>{
    widget:W,
    action:Option<M>,
    checked:bool,
    arrows:Option<Box<(M,M)>>,
}
pub(crate) type KeyButton<'a,M>=Control<Button<'a,M>,M>;
pub(crate) fn button<'a,M:Clone+'a>(body:impl Into<Element<'a,M>>)->KeyButton<'a,M>{
    Control{widget:btn(body),action:None,arrows:None,checked:false}
}
impl<'a,M:Clone+'a> Control<Button<'a,M>,M>{
    pub fn on_press(self,m:M)->Self{self.on_press_maybe(Some(m))}
    pub fn on_press_maybe(mut self,m:Option<M>)->Self{
        self.widget=self.widget.on_press_maybe(m.clone());
        self.action=m;
        self
    }
    pub fn width(mut self,w:impl Into<Length>)->Self{self.widget=self.widget.width(w);self}
    pub fn height(mut self,h:impl Into<Length>)->Self{self.widget=self.widget.height(h);self}
    pub fn padding(mut self,p:impl Into<Padding>)->Self{self.widget=self.widget.padding(p);self}
    pub fn style(mut self,s:impl Fn(&Theme,btn::Status)->btn::Style+'a)->Self{
        self.widget=self.widget.style(s);self
    }
}
pub(crate) fn checkbox<'a,M:Clone+'a>(name:impl Into<String>,checked:bool)->Control<Checkbox<'a,M>,M>{
    Control{widget:iced::widget::checkbox(name,checked).text_size(crate::typography::px(16)),action:None,arrows:None,checked}
}
impl<'a,M:Clone+'a> Control<Checkbox<'a,M>,M>{
    pub fn on_toggle(mut self,f:impl Fn(bool)->M+'a)->Self{
        self.action=Some(f(!self.checked));
        self.widget=self.widget.on_toggle(f);self
    }
    pub fn width(mut self,w:impl Into<Length>)->Self{self.widget=self.widget.width(w);self}
    pub fn text_size(mut self,n:u16)->Self{self.widget=self.widget.text_size(crate::typography::px(n));self}
    pub fn size(mut self,n:f32)->Self{self.widget=self.widget.size(n);self}
}
impl<'a,M:Clone+'a,W:Widget<M,Theme,Renderer>+'a> From<Control<W,M>> for Element<'a,M>{
    fn from(c:Control<W,M>)->Self{Element::new(c)}
}
impl<M:Clone,W:Widget<M,Theme,Renderer>> Widget<M,Theme,Renderer> for Control<W,M>{
    fn tag(&self)->tree::Tag{tree::Tag::of::<Focus>()}
    fn state(&self)->tree::State{tree::State::new(Focus::default())}
    fn children(&self)->Vec<Tree>{vec![Tree::new(&self.widget as &dyn Widget<M,Theme,Renderer>)]}
    fn diff(&self,t:&mut Tree){
        if t.children[0].tag!=self.widget.tag(){t.state.downcast_mut::<Focus>().0=false}
        t.children[0].diff(&self.widget as &dyn Widget<M,Theme,Renderer>);
        if self.action.is_none() && self.arrows.is_none(){t.state.downcast_mut::<Focus>().0=false}
    }
    fn size(&self)->Size<Length>{self.widget.size()}
    fn layout(&self,t:&mut Tree,r:&Renderer,l:&layout::Limits)->layout::Node{
        self.widget.layout(&mut t.children[0],r,l)
    }
    fn operate(&self,t:&mut Tree,l:Layout<'_>,r:&Renderer,op:&mut dyn Operation){
        if self.action.is_some() || self.arrows.is_some(){
            op.container(None,l.bounds(),&mut |op|op.focusable(t.state.downcast_mut::<Focus>(),None))
        }
        self.widget.operate(&mut t.children[0],l,r,op);
    }
    fn on_event(&mut self,t:&mut Tree,e:Event,l:Layout<'_>,c:mouse::Cursor,r:&Renderer,clip:&mut dyn Clipboard,shell:&mut Shell<'_,M>,v:&Rectangle)->event::Status{
        let f=t.state.downcast_mut::<Focus>();
        if matches!(&e,Event::Mouse(mouse::Event::ButtonPressed(_))){f.0=false}
        if f.0 {
            if let (Some(pair),Event::Keyboard(KeyEvent::KeyPressed{key:Key::Named(key),modifiers,..}))=(&self.arrows,&e){
                if modifiers.is_empty(){
                    let action=match key {
                        Named::ArrowUp|Named::ArrowLeft=>Some(&pair.0),
                        Named::ArrowDown|Named::ArrowRight=>Some(&pair.1),
                        _=>None,
                    };
                    if let Some(m)=action{shell.publish(m.clone());return event::Status::Captured}
                }
            }
            if let Event::Keyboard(KeyEvent::KeyPressed{key:Key::Named(Named::Enter|Named::Space),modifiers,..})=&e{
                if modifiers.is_empty(){
                    if let Some(m)=self.action.clone(){
                        f.0=false;
                        shell.publish(m);
                        return event::Status::Captured
                    }
                }
            }
        }
        self.widget.on_event(&mut t.children[0],e,l,c,r,clip,shell,v)
    }
    fn draw(&self,t:&Tree,r:&mut Renderer,theme:&Theme,style:&renderer::Style,l:Layout<'_>,c:mouse::Cursor,v:&Rectangle){
        self.widget.draw(&t.children[0],r,theme,style,l,c,v);
        if t.state.downcast_ref::<Focus>().0{
            r.fill_quad(renderer::Quad{bounds:l.bounds().expand(2.),border:Border{width:2.,radius:3.into(),color:theme.palette().text},..Default::default()},iced::Color::TRANSPARENT);
        }
    }
    fn overlay<'b>(&'b mut self,t:&'b mut Tree,l:Layout<'_>,r:&Renderer,v:iced::Vector)->Option<iced::advanced::overlay::Element<'b,M,Theme,Renderer>>{
        self.widget.overlay(&mut t.children[0],l,r,v)
    }
    fn mouse_interaction(&self,t:&Tree,l:Layout<'_>,c:mouse::Cursor,v:&Rectangle,r:&Renderer)->mouse::Interaction{
        self.widget.mouse_interaction(&t.children[0],l,c,v,r)
    }
}

// Keep the workspace widget tree (scroll, cursor and focus) parked while finding.
// Only the visible tree participates in events, operations, drawing or overlays.
struct Slot<'a>{body:Element<'a,crate::Msg>,index:usize}
pub fn screen(body:Element<'_,crate::Msg>,finding:bool)->Element<'_,crate::Msg>{
    Element::new(Slot{body,index:usize::from(finding)})
}
struct Parked;
impl Widget<crate::Msg,Theme,Renderer> for Slot<'_>{
    fn tag(&self)->tree::Tag{tree::Tag::of::<Parked>()}
    fn children(&self)->Vec<Tree>{
        let mut v=vec![Tree::empty(),Tree::empty()];
        v[self.index]=Tree::new(&self.body);v
    }
    fn diff(&self,t:&mut Tree){
        t.children[self.index].diff(&self.body);
        if self.index==0{t.children[1]=Tree::empty()}
    }
    fn size(&self)->Size<Length>{self.body.as_widget().size()}
    fn layout(&self,t:&mut Tree,r:&Renderer,l:&layout::Limits)->layout::Node{
        self.body.as_widget().layout(&mut t.children[self.index],r,l)
    }
    fn operate(&self,t:&mut Tree,l:Layout<'_>,r:&Renderer,op:&mut dyn Operation){
        self.body.as_widget().operate(&mut t.children[self.index],l,r,op)
    }
    fn on_event(&mut self,t:&mut Tree,e:Event,l:Layout<'_>,c:mouse::Cursor,r:&Renderer,clip:&mut dyn Clipboard,shell:&mut Shell<'_,crate::Msg>,v:&Rectangle)->event::Status{
        self.body.as_widget_mut().on_event(&mut t.children[self.index],e,l,c,r,clip,shell,v)
    }
    fn draw(&self,t:&Tree,r:&mut Renderer,theme:&Theme,style:&renderer::Style,l:Layout<'_>,c:mouse::Cursor,v:&Rectangle){
        self.body.as_widget().draw(&t.children[self.index],r,theme,style,l,c,v)
    }
    fn mouse_interaction(&self,t:&Tree,l:Layout<'_>,c:mouse::Cursor,v:&Rectangle,r:&Renderer)->mouse::Interaction{
        self.body.as_widget().mouse_interaction(&t.children[self.index],l,c,v,r)
    }
    fn overlay<'b>(&'b mut self,t:&'b mut Tree,l:Layout<'_>,r:&Renderer,v:iced::Vector)->Option<iced::advanced::overlay::Element<'b,crate::Msg,Theme,Renderer>>{
        self.body.as_widget_mut().overlay(&mut t.children[self.index],l,r,v)
    }
}

use iced::widget::PickList;
use std::borrow::Borrow;
pub(crate) fn picker<'a,T,L,M>(options:L,selected:Option<T>,choose:impl Fn(T)->M+'a)->Control<PickList<'a,T,L,T,M>,M>
where T:Clone+ToString+PartialEq+'a,L:Borrow<[T]>+'a,M:Clone+'a{
    let list=options.borrow();
    let at=list.iter().position(|t|Some(t)==selected.as_ref());
    let n=list.len();
    let arrows=(n>0).then(||{
        let previous=at.map_or(n-1,|i|(i+n-1)%n);
        let next=at.map_or(0,|i|(i+1)%n);
        Box::new((choose(list[previous].clone()),choose(list[next].clone())))
    });
    Control{widget:PickList::new(options,selected,choose).text_size(crate::typography::px(16)),checked:false,arrows,action:None}
}
impl<'a,T,L,M> Control<PickList<'a,T,L,T,M>,M>
where T:Clone+ToString+PartialEq+'a,L:Borrow<[T]>+'a,M:Clone+'a{
    pub fn padding(mut self,p:impl Into<Padding>)->Self{self.widget=self.widget.padding(p);self}
    pub fn width(mut self,w:impl Into<Length>)->Self{self.widget=self.widget.width(w);self}
    pub fn text_size(mut self,n:u16)->Self{self.widget=self.widget.text_size(crate::typography::px(n));self}
    pub fn placeholder(mut self,s:impl Into<String>)->Self{self.widget=self.widget.placeholder(s);self}
}
pub fn level<'a,M:Clone+'a>(min:u8,max:u8,value:u8,change:impl Fn(u8)->M+'a)->Element<'a,M>{
    let arrows=Some(Box::new((change(value.saturating_sub(5).max(min)),change(value.saturating_add(5).min(max)))));
    Control{widget:iced::widget::slider(min..=max,value,change).step(5u8).width(Length::Fill),action:None,checked:false,arrows}.into()
}
