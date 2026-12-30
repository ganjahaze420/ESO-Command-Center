use iced::advanced::{
    layout, mouse, overlay, renderer,
    widget::{Operation, Tree},
    Clipboard, Layout, Shell, Widget,
};

use iced::{event, Element, Event, Length, Point, Rectangle, Size, Vector};

const GAP: f32 = 14.0;

// Find the lowest available position that
// accommodates a widget's complete width.
fn placement(heights: &[f32], span: usize) -> (usize, f32) {
    let span = span.clamp(1, heights.len());

    let mut best_column = 0;
    let mut best_y = f32::INFINITY;

    for column in 0..=heights.len() - span {
        let y = heights[column..column + span]
            .iter()
            .copied()
            .fold(0.0_f32, f32::max);

        if y < best_y {
            best_column = column;
            best_y = y;
        }
    }

    (best_column, best_y)
}

fn occupy(heights: &mut [f32], column: usize, span: usize, y: f32, height: f32) {
    for value in &mut heights[column..column + span] {
        *value = y + height + GAP;
    }
}

pub struct Glass {
    pub blur:Option<iced::widget::image::Handle>,
    pub opacity:f32,pub dim:f32,pub edge:bool,pub shadow:bool,
    pub width:f32,pub height:f32,pub rail:bool,
}
impl Glass {
    fn backdrop(&self,renderer:&mut iced::Renderer,bounds:Rectangle,viewport:&Rectangle){
        use iced::advanced::{Renderer as _,image::{Image,Renderer as _}};

        let Some(clip)=bounds.intersection(viewport) else{return};
        if let Some(handle)=&self.blur {
            let dimensions=renderer.measure_image(handle);
            let scale=(self.width/dimensions.width as f32).max(self.height/dimensions.height as f32);
            let w=dimensions.width as f32*scale;
            let h=dimensions.height as f32*scale;
            let rect=Rectangle{x:viewport.x+if self.rail{-242.}else{0.}+(self.width-w)*0.5,
                y:viewport.y+(self.height-h)*0.5,width:w,height:h};
            renderer.with_layer(clip,|r|r.draw_image(Image::new(handle.clone()),rect));
        }
    }
    fn paint(&self,renderer:&mut iced::Renderer,bounds:Rectangle,hover:bool,theme:&iced::Theme){
        use iced::{Color,Border,advanced::Renderer as _};
        let bright=crate::appearance::palette(theme).light();
        let mut color=if bright{Color::from_rgb8(243,240,222)}else{Color::from_rgb8(14,32,25)};
        color.a=1.-(1.-self.opacity)*(1.-self.dim);
        let border=Color::from_rgba(0.96,0.81,0.55,if hover{0.85}else if self.edge{0.49}else{0.12});
        renderer.fill_quad(renderer::Quad{
            bounds,border:Border{radius:12.into(),width:1.,color:border},
            shadow:iced::Shadow{color:Color::from_rgba(0.,0.,0.,if self.shadow{0.32}else{0.}),
                offset:Vector::new(0.,4.),blur_radius:if self.shadow{12.}else{0.}},
        },color);
        if self.edge && bounds.width>28. {
            renderer.fill_quad(renderer::Quad{bounds:Rectangle{x:bounds.x+14.,y:bounds.y+1.,width:bounds.width-28.,height:1.},..Default::default()},Color::from_rgba(1.,0.93,0.7,0.21));
        }
    }
}

pub struct Masonry<'a, Message> {
    free:Option<(f32,Vec<crate::scenery::BoxPos>,bool)>,
    glass:Option<Glass>,
    columns: usize,
    unit: f32,
    spans: Vec<usize>,
    children: Vec<Element<'a, Message>>,
}

impl<'a, Message> Masonry<'a, Message> {
    pub fn panel(widget:Element<'a,Message>,glass:Glass)->Self{
        let mut v=Self::new(1,0.,vec![(1,widget)]);
        v.glass=Some(glass);v
    }
    pub fn free(height:f32,items:Vec<(crate::scenery::BoxPos,Element<'a,Message>)>,guides:bool)->Self{
        let (boxes,children)=items.into_iter().unzip();
        Self{free:Some((height,boxes,guides)),glass:None,columns:1,unit:0.,spans:vec![],children}
    }
    pub fn new(columns: u64, unit: f32, items: Vec<(u64, Element<'a, Message>)>) -> Self {
        let (spans, children) = items
            .into_iter()
            .map(|(span, child)| (span as usize, child))
            .unzip();

        Self {
            free:None,glass:None,
            columns: columns.clamp(1, 4) as usize,
            unit,
            spans,
            children,
        }
    }
}

impl<'a, Message> Widget<Message, iced::Theme, iced::Renderer> for Masonry<'a, Message> {
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Fill,
            height: Length::Shrink,
        }
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        if self.glass.is_some(){
            let node=self.children[0].as_widget().layout(&mut tree.children[0],renderer,limits);
            return layout::Node::with_children(node.size(),vec![node])
        }
        if let Some((height,boxes,_))=&self.free{
            let width=limits.max().width;
            let nodes=self.children.iter().zip(&mut tree.children).zip(boxes).map(|((child,state),b)|{
                let size=Size::new(b.w.min(width),b.h);
                let limits=layout::Limits::new(size,size);
                child.as_widget().layout(state,renderer,&limits).move_to(Point::new(b.x.min((width-size.width).max(0.)),b.y))
            }).collect();
            return layout::Node::with_children(Size::new(width,*height),nodes)
        }
        let total_width = self.unit * self.columns as f32 + GAP * (self.columns - 1) as f32;

        let width = total_width.min(limits.max().width).max(1.0);

        let unit = (width - GAP * (self.columns - 1) as f32).max(1.0) / self.columns as f32;

        let mut heights = vec![0.0_f32; self.columns];
        let mut nodes = Vec::with_capacity(self.children.len());

        for ((child, state), requested) in self
            .children
            .iter()
            .zip(&mut tree.children)
            .zip(&self.spans)
        {
            let span = (*requested).clamp(1, self.columns);

            let child_width = unit * span as f32 + GAP * (span - 1) as f32;

            let child_limits = layout::Limits::new(
                Size::new(child_width, 0.0),
                Size::new(child_width, f32::INFINITY),
            );

            let node = child.as_widget().layout(state, renderer, &child_limits);

            let (column, y) = placement(&heights, span);
            let height = node.size().height;
            let x = column as f32 * (unit + GAP);

            occupy(&mut heights, column, span, y, height);

            nodes.push(node.move_to(Point::new(x, y)));
        }

        let height = (heights.iter().copied().fold(0.0_f32, f32::max) - GAP).max(0.0);

        layout::Node::with_children(Size::new(width, height), nodes)
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds(), &mut |op| {
            for ((child, state), child_layout) in self
                .children
                .iter()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                child.as_widget().operate(state, child_layout, renderer, op);
            }
        });
    }

    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        let mut result = event::Status::Ignored;

        for ((child, state), child_layout) in self
            .children
            .iter_mut().rev()
            .zip(tree.children.iter_mut().rev())
            .zip(layout.children().rev())
        {
            let status = child.as_widget_mut().on_event(
                state,
                event.clone(),
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );

            if status == event::Status::Captured {
                result = event::Status::Captured;
                if self.free.is_some(){break}
            }
        }

        result
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, state), child_layout)| {
                child
                    .as_widget()
                    .mouse_interaction(state, child_layout, cursor, viewport, renderer)
            })
            .find(|interaction| *interaction != mouse::Interaction::None)
            .unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(glass)=&self.glass{
            use iced::advanced::Renderer as _;
            // A popped clip returns to an earlier drawing layer. Start a fresh
            // foreground layer or the clipped blur covers text and controls.
            let bounds=layout.bounds();
            glass.backdrop(renderer,bounds,viewport);
            renderer.with_layer(*viewport,|r|{
                glass.paint(r,bounds,cursor.is_over(bounds),theme);
                if let Some(child)=layout.children().next(){
                    self.children[0].as_widget().draw(&tree.children[0],r,theme,style,child,cursor,viewport);
                }
            });
            return;
        }
        if matches!(self.free,Some((_,_,true))){
            use iced::advanced::Renderer as _;
            let b=layout.bounds();
            let ink=iced::Color::from_rgba(0.95,0.8,0.5,0.24);
            for x in (0..b.width as usize).step_by(48){
                renderer.fill_quad(renderer::Quad{bounds:Rectangle{x:b.x+x as f32,width:1.,..b},..Default::default()},ink);
            }
            for y in (0..b.height as usize).step_by(48){
                renderer.fill_quad(renderer::Quad{bounds:Rectangle{y:b.y+y as f32,height:1.,..b},..Default::default()},ink);
            }
        }
        for ((child, state), child_layout) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            if child_layout.bounds().intersection(viewport).is_some() {
                child.as_widget().draw(
                    state,
                    renderer,
                    theme,
                    style,
                    child_layout,
                    cursor,
                    viewport,
                );
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        overlay::from_children(&mut self.children, tree, layout, renderer, translation)
    }
}

impl<'a, Message: 'a> From<Masonry<'a, Message>> for Element<'a, Message> {
    fn from(value: Masonry<'a, Message>) -> Self {
        Element::new(value)
    }
}

#[cfg(test)]
mod packing_tests {
    use super::*;

    #[test]
    fn empty_columns_start_at_top() {
        assert_eq!(placement(&[0.0, 0.0, 0.0], 1), (0, 0.0));
    }

    #[test]
    fn shortest_column_selected() {
        assert_eq!(placement(&[200.0, 80.0, 140.0], 1), (1, 80.0));
    }

    #[test]
    fn multi_column_widget_uses_clear_span() {
        assert_eq!(placement(&[200.0, 40.0, 60.0, 150.0], 2), (1, 60.0));
    }

    #[test]
    fn full_width_clears_all_columns() {
        assert_eq!(placement(&[200.0, 80.0, 140.0], 3), (0, 200.0));
    }

    #[test]
    fn independent_vertical_growth() {
        let mut heights = vec![0.0, 0.0];

        occupy(&mut heights, 0, 1, 0.0, 100.0);
        occupy(&mut heights, 1, 1, 0.0, 220.0);

        assert_eq!(placement(&heights, 1), (0, 114.0));
    }

    #[test]
    fn consistent_spacing() {
        let mut heights = vec![0.0, 0.0];

        occupy(&mut heights, 0, 2, 40.0, 100.0);

        assert_eq!(heights, vec![154.0, 154.0]);
    }

    #[test]
    fn single_column_layout() {
        assert_eq!(placement(&[120.0], 1), (0, 120.0));
    }

    #[test]
    fn equal_heights_prefer_leftmost_column() {
        assert_eq!(placement(&[80.0, 80.0, 80.0], 2), (0, 80.0));
    }
}
