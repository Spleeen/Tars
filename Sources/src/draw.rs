// Tars - Direct2D et DirectWrite, transparence prémultipliée - 01/01/2027 - Nicolas Richard
use crate::{model::*,wide};
use std::{cell::RefCell,collections::HashMap,ptr::{null_mut},f32::consts::TAU};
use windows::{core::{PCWSTR,Result},Win32::{Graphics::{Direct2D::{*,Common::*},DirectWrite::*,Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM},Foundation::RECT as Bounds}};
use windows_numerics::Vector2;
use windows_sys::Win32::UI::Accessibility::HIGHCONTRASTW;
use windows_sys::Win32::{Foundation::*,Graphics::Gdi::*,UI::WindowsAndMessaging::*};
pub type Color=u32;
// Les seuils suivent le pourcentage arrondi affiché dans les panneaux et la barre.
pub const LOAD_GREEN_MAX:f64=33.;
pub const LOAD_AMBER_MAX:f64=80.;
#[test]fn load_color_follows_the_displayed_percentage(){
    for dark in [true,false]{
        let mut c=Theme::new(&Prefs::default(),dark);
        c.colors=true;
        for (v,expected) in [(33.,c.green),(34.,c.amber),(70.,c.amber),(80.,c.amber),
            (80.4,c.amber),(80.5,c.amber),(80.6,c.red),(81.,c.red),(100.,c.red)]{
            assert_eq!(c.status(v),expected,"{v}");
        }
        c.colors=false;assert_eq!(c.status(99.),c.blue);
    }
}
pub fn mix(a:Color,b:Color,amount:u32)->Color{
    let part=|n:u32|(((a>>n)&255)*(100-amount)+((b>>n)&255)*amount)/100;
    part(16)<<16|part(8)<<8|part(0)
}
pub fn rgb(c:Color)->u32{(c&255)<<16|(c&0xff00)|((c>>16)&255)}
pub fn px(v:i32,dpi:u32)->i32{(v as f64*dpi as f64/96.).round() as i32}
#[derive(Clone,Copy)]
pub struct Theme{
    pub dark:bool,pub bg:Color,pub card:Color,pub ink:Color,pub muted:Color,pub line:Color,
    pub blue:Color,pub gray:Color,pub green:Color,pub amber:Color,pub red:Color,pub selected:Color,pub track:Color,
    pub positive:Color,pub high:bool,pub colors:bool
}
impl Theme{
    pub fn new(p:&Prefs,dark:bool)->Self{
        let pair=|a,b|if dark{a}else{b};
        let blue=match p[Accent]{1=>pair(0xb9a9ff,0x6844d6),2=>pair(0x50e1df,0x006f75),3=>pair(0xffba70,0xa55000),
            5=>pair(0x4bddab,0x006c4c),4=>pair(0xf5f6fb,0x14141b),_=>pair(0x66b2ff,0x005ec2)};
        let mut v=Self{dark,bg:pair(0x17191f,0xf1f3f6),card:pair(0x22252d,0xffffff),ink:pair(0xf9faff,0x14161b),
            muted:pair(0xb6bdcd,0x545e70),line:pair(0x353942,0xdbdfe7),blue,gray:pair(0x999ba1,0x686b72),
            green:pair(0x4bddab,0x006c4c),amber:pair(0xffb345,0x9e5100),red:pair(0xff7372,0xbc2030),
            selected:if p[Accent]==5{0x006548}else{pair(0x125db7,0x0064c0)},track:pair(0x494b5b,0xd2d5dc),positive:0xffffff,
            high:false,colors:p.on(Thresholds)};
        if p[Accent]==4{
            v.blue=v.ink;v.amber=v.ink;v.green=v.ink;v.red=v.ink;v.colors=false;
        }else if p[Accent]==6{
            if let Ok(bytes)=< [u8;4] >::try_from(crate::model::registry(r"Software\Microsoft\Windows\DWM","AccentColor")){
                let raw=rgb(u32::from_le_bytes(bytes));v.blue=mix(raw,v.ink,if dark{60}else{65});
            }
        }
        v.selected=v.blue;v.positive=if dark{0x10131a}else{0xffffff};
        unsafe{
            let mut hc=HIGHCONTRASTW{cbSize:std::mem::size_of::<HIGHCONTRASTW>()as u32,..Default::default()};
            if SystemParametersInfoW(SPI_GETHIGHCONTRAST,hc.cbSize,(&mut hc as *mut HIGHCONTRASTW).cast(),0)!=0&&hc.dwFlags&1!=0{
                v.high=true;v.card=rgb(GetSysColor(COLOR_WINDOW));v.bg=v.card;v.ink=rgb(GetSysColor(COLOR_WINDOWTEXT));
                v.muted=v.ink;v.gray=v.ink;v.green=v.ink;v.amber=v.ink;v.red=v.ink;v.blue=v.ink;
                v.track=rgb(GetSysColor(COLOR_GRAYTEXT));v.selected=rgb(GetSysColor(COLOR_HIGHLIGHT));v.positive=rgb(GetSysColor(COLOR_HIGHLIGHTTEXT));v.line=v.ink;
            }
        }
        v
    }
    pub fn secondary(&self)->u32{if self.blue==self.ink{self.muted}else if self.dark{0xc3acff}else{0x7044bd}}
    pub fn status(&self,v:f64)->Color{if !self.colors{self.blue}else if v<0.{self.muted}else if v.round_ties_even()>LOAD_AMBER_MAX{self.red}else if v.round_ties_even()>LOAD_GREEN_MAX{self.amber}else{self.green}}
    pub fn heat(&self,f:&Frame)->Color{
        let limit=if f.limit>0.{f.limit}else{95.};
        let target=if f.gpu_target>0.{f.gpu_target}else{limit-15.};
        if !self.colors||f.temp<0.{self.muted}else if f.temp>=limit{self.red}else if f.temp>=target{self.amber}else{self.green}
    }
}
fn color(c:u32,a:f32)->D2D1_COLOR_F{D2D1_COLOR_F{r:((c>>16)&255)as f32/255.,g:((c>>8)&255)as f32/255.,b:(c&255)as f32/255.,a}}
pub fn point(x:f32,y:f32)->Vector2{Vector2{X:x,Y:y}}
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Align{Left,Center,Right}
pub use Align::*;
#[derive(Default)]
struct Library{
    graphics:Option<ID2D1Factory>,write:Option<IDWriteFactory>,
    fonts:HashMap<(u16,bool,bool,u8),IDWriteTextFormat>,
}
thread_local!{static LIB:RefCell<Library>=RefCell::new(Library::default());}
// Release all DirectWrite formats and graphics factories before COM and the DLL loader shut down.
pub fn release(){
    LIB.with_borrow_mut(|cache|{
        cache.fonts.clear();cache.write=None;cache.graphics=None;
    });
}
unsafe fn factories()->Result<(ID2D1Factory,IDWriteFactory)>{
    LIB.with_borrow_mut(|v|{
        if v.graphics.is_none(){v.graphics=Some(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED,None)?);}
        if v.write.is_none(){v.write=Some(DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?);}
        Ok((v.graphics.as_ref().unwrap().clone(),v.write.as_ref().unwrap().clone()))
    })
}
struct Dib {dc:HDC,bitmap:HBITMAP,original:HGDIOBJ,data:*mut u8}
impl Drop for Dib{
    fn drop(&mut self){unsafe{
        if !self.original.is_null(){SelectObject(self.dc,self.original);}
        if !self.bitmap.is_null(){DeleteObject(self.bitmap);}
        if !self.dc.is_null(){DeleteDC(self.dc);}
    }}
}
// The text order of a panel is stable. A bounded list makes a hit allocation-free
// and is discarded with the surface on close, lock or DPI change.
struct LayoutEntry{label:String,style:(u16,bool,bool,u8),width:f32,height:f32,layout:IDWriteTextLayout}
#[derive(Default)]
struct TextCache{next:usize,entries:Vec<LayoutEntry>,enabled:bool}
pub struct Surface{
    labels:RefCell<TextCache>,
    target:ID2D1DCRenderTarget,brush:ID2D1SolidColorBrush,d2d:ID2D1Factory,dw:IDWriteFactory,dib:Dib,
    pub width:i32,pub height:i32,pub dpi:u32,pub scale:f32,pub transparent:bool
}
impl Surface{
    pub fn new(w:i32,h:i32,dpi:u32,transparent:bool)->Result<Self>{unsafe{
        if w<1||h<1||w>16384||h>16384||dpi==0{return Err(windows::core::Error::from_thread())}
        let (d2d,dw)=factories()?;
        let mut dib=Dib{dc:CreateCompatibleDC(null_mut()),bitmap:null_mut(),original:null_mut(),data:null_mut()};
        if dib.dc.is_null(){return Err(windows::core::Error::from_thread());}
        let info=BITMAPINFO{bmiHeader:BITMAPINFOHEADER{biSize:std::mem::size_of::<BITMAPINFOHEADER>()as u32,biWidth:w,biHeight:-h,biPlanes:1,biBitCount:32,biCompression:BI_RGB,..Default::default()},..Default::default()};
        let mut buf=null_mut();dib.bitmap=CreateDIBSection(dib.dc,&info,DIB_RGB_COLORS,&mut buf,null_mut(),0);
        if dib.bitmap.is_null()||buf.is_null(){return Err(windows::core::Error::from_thread());}
        dib.original=SelectObject(dib.dc,dib.bitmap);dib.data=buf.cast();
        let properties=D2D1_RENDER_TARGET_PROPERTIES{r#type:D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat:D2D1_PIXEL_FORMAT{format:DXGI_FORMAT_B8G8R8A8_UNORM,alphaMode:if transparent{D2D1_ALPHA_MODE_PREMULTIPLIED}else{D2D1_ALPHA_MODE_IGNORE}},
            dpiX:dpi as f32,dpiY:dpi as f32,..Default::default()};
        let target=d2d.CreateDCRenderTarget(&properties)?;
        let bounds=Bounds{left:0,top:0,right:w,bottom:h};
        target.BindDC(windows::Win32::Graphics::Gdi::HDC(dib.dc),&bounds)?;
        target.SetTextAntialiasMode(if transparent{D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE}else{D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE});
        let brush=target.CreateSolidColorBrush(&color(0,1.),None)?;
        Ok(Self{labels:RefCell::default(),target,brush,d2d,dw,dib,width:w,height:h,dpi,scale:dpi as f32/96.,transparent})
    }}
    pub fn resized(&self,w:i32,h:i32,d:u32)->bool{self.width!=w||self.height!=h||self.dpi!=d}
    pub fn begin(&self,background:Color){unsafe{
        self.labels.borrow_mut().next=0;
        self.target.BeginDraw();
        // Alpha 1 keeps empty pixels clickable yet lets over 99.6% of the taskbar through.
        self.target.Clear(Some(&color(background,if self.transparent{1./255.}else{1.})));
    }}
    pub fn finish(&self)->bool{
        let mut cache=self.labels.borrow_mut();
        let used=cache.next;cache.entries.truncate(used);
        unsafe{self.target.EndDraw(None,None).is_ok()}
    }
    pub fn cache_text(&self,enabled:bool){self.labels.borrow_mut().enabled=enabled;}
    pub fn present(&self,window:HWND,left:i32,crop:crate::visibility::Slice)->bool{
        let dest=POINT{x:left,y:crop.top};
        let size=SIZE{cx:self.width,cy:crop.height};
        let alpha=BLENDFUNCTION{BlendOp:AC_SRC_OVER as u8,BlendFlags:0,SourceConstantAlpha:255,AlphaFormat:AC_SRC_ALPHA as u8};
        unsafe{UpdateLayeredWindow(window,null_mut(),&dest,&size,self.dib.dc,&POINT{x:0,y:crop.source},0,&alpha,ULW_ALPHA)!=0}
    }
    pub fn blit(&self,dc:HDC,x:i32,y:i32){unsafe{BitBlt(dc,x,y,self.width,self.height,self.dib.dc,0,0,SRCCOPY);}}
    pub fn hdc(&self)->HDC{self.dib.dc}
    pub fn pixels(&self)->&[u8]{unsafe{std::slice::from_raw_parts(self.dib.data,(self.width*self.height*4)as usize)}}
    pub fn align(&self,x:f32)->f32{(x*self.scale).round()/self.scale}
    fn rect(&self,x:f32,y:f32,w:f32,h:f32)->D2D_RECT_F{
        D2D_RECT_F{left:self.align(x),top:self.align(y),right:self.align(x+w),bottom:self.align(y+h)}
    }
    fn ink(&self,c:u32,alpha:f32)->&ID2D1SolidColorBrush{unsafe{self.brush.SetColor(&color(c,alpha));}&self.brush}
    pub fn fill(&self,x:f32,y:f32,w:f32,h:f32,c:u32,r:f32){self.opacity(x,y,w,h,c,r,1.);}
    pub fn opacity(&self,x:f32,y:f32,w:f32,h:f32,c:u32,r:f32,alpha:f32){
        if w<=0.||h<=0.{return}
        let rect=self.rect(x,y,w,h);unsafe{
            if r==0.{self.target.FillRectangle(&rect,self.ink(c,alpha));}else{
            self.target.FillRoundedRectangle(&D2D1_ROUNDED_RECT{rect,radiusX:r,radiusY:r},self.ink(c,alpha));}
        }
    }
    pub fn stroke(&self,x:f32,y:f32,w:f32,h:f32,c:Color,r:f32,weight:f32){
        let s=weight/self.scale*0.5;let mut rect=self.rect(x,y,w,h);
        rect.left+=s;rect.top+=s;rect.right-=s;rect.bottom-=s;
        unsafe{self.target.DrawRoundedRectangle(&D2D1_ROUNDED_RECT{rect,radiusX:r,radiusY:r},self.ink(c,1.),s*2.,None);}
    }
    pub fn clip(&self,x:f32,y:f32,w:f32,h:f32){unsafe{self.target.PushAxisAlignedClip(&self.rect(x,y,w,h),D2D1_ANTIALIAS_MODE_ALIASED);}}
    pub fn unclip(&self){unsafe{self.target.PopAxisAlignedClip();}}
    pub fn dot(&self,x:f32,y:f32,r:f32,c:Color){
        unsafe{self.target.FillEllipse(&D2D1_ELLIPSE{point:point(x,y),radiusX:r,radiusY:r},self.ink(c,1.));}
    }
    // A single filled path and stroke for the whole trace. The control points keep
    // extrema exact and the geometry inside the measured interval.
    pub fn glyph_path(&self,start:(f32,f32),curves:&[[f32;6]],color:u32,weight:f32){
        unsafe{
            let Ok(path)=self.d2d.CreatePathGeometry()else{return};
            let Ok(sink)=path.Open()else{return};
            sink.BeginFigure(point(start.0,start.1),if weight==0.{D2D1_FIGURE_BEGIN_FILLED}else{D2D1_FIGURE_BEGIN_HOLLOW});
            for &[a,b,d,e,x,y] in curves{
                sink.AddBezier(&D2D1_BEZIER_SEGMENT{point1:point(a,b),point2:point(d,e),point3:point(x,y)});
            }
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            if sink.Close().is_err(){return;}
            if weight==0.{self.target.FillGeometry(&path,self.ink(color,1.),None);}
            else{self.target.DrawGeometry(&path,self.ink(color,1.),weight,None);}
        }
    }
    pub fn segment(&self,a:(f32,f32),b:(f32,f32),ink:u32,width:f32){
        unsafe{self.target.DrawLine(point(a.0,a.1),point(b.0,b.1),self.ink(ink,1.),width,None);}
    }
    pub fn trace(&self,pts:&[(f32,f32)],baseline:f32,c:u32,alpha:f32,weight:f32,zones:Option<(f32,f32,u32,u32)>){
        let Some(&(x0,y0))=pts.first()else{return};
        if pts.len()==1{self.dot(x0,y0,weight,c);return;}
        unsafe{
            let Ok(path)=self.d2d.CreatePathGeometry()else{return};let Ok(sink)=path.Open()else{return};
            sink.BeginFigure(point(x0,y0),D2D1_FIGURE_BEGIN_FILLED);
            for edge in pts.windows(2){
                let ((x,y),(u,v))=(edge[0],edge[1]);
                if u-x>2.5{
                    let t=(u-x)*0.36;
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT{point1:point(x+t,y),point2:point(u-t,v),point3:point(u,v)});
                }else{sink.AddLine(point(u,v));}
            }
            let (last,_)=pts[pts.len()-1];
            sink.SetSegmentFlags(D2D1_PATH_SEGMENT_FORCE_UNSTROKED);
            sink.AddLine(point(last,baseline));sink.AddLine(point(x0,baseline));
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            if sink.Close().is_err(){return;}
            if alpha>0.{self.target.FillGeometry(&path,self.ink(c,alpha),None);}
            self.target.DrawGeometry(&path,self.ink(c,1.),weight,None);
            if let Some((a,r,orange,red))=zones{
                for (line,tint) in [(a,orange),(r,red)]{
                    self.clip(x0-2.,-2.,last-x0+4.,line+2.);
                    self.target.DrawGeometry(&path,self.ink(tint,1.),weight,None);
                    self.unclip();
                }
            }
        }
    }
    pub fn thermometer(&self,x:f32,y:f32,c:u32){
        self.stroke(x+3.,y,7.,14.,c,3.5,1.5*self.scale);
        self.dot(x+6.5,y+13.,4.7,c);
        self.fill(x+5.5,y+6.,2.,8.,c,1.);
    }
    pub fn arc(&self,x:f32,y:f32,r:f32,weight:f32,from:f32,len:f32,c:Color){
        if len<=0.||r<1.{return}
        unsafe{
            if len>=0.99999{self.target.DrawEllipse(&D2D1_ELLIPSE{point:point(x,y),radiusX:r,radiusY:r},self.ink(c,1.),weight,None);return;}
            let Ok(path)=self.d2d.CreatePathGeometry()else{return};let Ok(sink)=path.Open()else{return};
            let pt=|v:f32|point(x+(v*TAU).sin()*r,y-(v*TAU).cos()*r);
            sink.BeginFigure(pt(from),D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddArc(&D2D1_ARC_SEGMENT{point:pt(from+len),size:D2D_SIZE_F{width:r,height:r},rotationAngle:0.,
                sweepDirection:D2D1_SWEEP_DIRECTION_CLOCKWISE,arcSize:if len>0.5{D2D1_ARC_SIZE_LARGE}else{D2D1_ARC_SIZE_SMALL}});
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            if sink.Close().is_ok(){self.target.DrawGeometry(&path,self.ink(c,1.),weight,None);}
        }
    }
    fn format(&self,size:f32,bold:bool,symbol:bool,align:Align)->Result<IDWriteTextFormat>{
        LIB.with_borrow_mut(|lib|unsafe{
            let key=((size*10.)as u16,bold,symbol,align as u8);
            if let Some(fmt)=lib.fonts.get(&key){return Ok(fmt.clone())}
            let font=wide(if symbol{"Segoe Fluent Icons"}else{"Segoe UI"});
            let text=self.dw.CreateTextFormat(PCWSTR(font.as_ptr()),None,if bold{DWRITE_FONT_WEIGHT_SEMI_BOLD}else{DWRITE_FONT_WEIGHT_NORMAL},DWRITE_FONT_STYLE_NORMAL,DWRITE_FONT_STRETCH_NORMAL,size,PCWSTR(wide("").as_ptr()))?;
            text.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            text.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            text.SetTextAlignment(match align{Center=>DWRITE_TEXT_ALIGNMENT_CENTER,Right=>DWRITE_TEXT_ALIGNMENT_TRAILING,Left=>DWRITE_TEXT_ALIGNMENT_LEADING})?;
            let mark=self.dw.CreateEllipsisTrimmingSign(&text)?;
            text.SetTrimming(&DWRITE_TRIMMING{granularity:DWRITE_TRIMMING_GRANULARITY_CHARACTER,..Default::default()},&mark)?;
            lib.fonts.insert(key,text.clone());Ok(text)
        })
    }
    pub fn label(&self,s:&str,x:f32,y:f32,w:f32,h:f32,c:u32,size:f32,align:Align,bold:bool){
        self.print(s,x,y,w,h,c,size,align,bold,false);
    }
    pub fn legible(&self,s:&str,x:f32,y:f32,w:f32,h:f32,c:u32,size:f32,align:Align,dark:bool){
        if self.transparent{
            self.label(s,x,y+1./self.scale,w,h,if dark{0x15161c}else{0xffffff},size,align,true);
        }
        self.label(s,x,y,w,h,c,size,align,true);
    }
    pub fn icon(&self,s:&str,x:f32,y:f32,w:f32,h:f32,c:u32,size:f32){
        self.print(s,x,y,w,h,c,size,Center,false,true);
    }
    fn print(&self,s:&str,x:f32,y:f32,w:f32,h:f32,c:u32,size:f32,align:Align,bold:bool,icon:bool){
        if w<1.||h<1.||s.is_empty(){return}
        let rect=self.rect(x,y,w,h);
        let style=((size*10.)as u16,bold,icon,align as u8);
        let (width,height)=(rect.right-rect.left,rect.bottom-rect.top);
        let mut cache=self.labels.borrow_mut();
        let index=cache.next;
        let reuse=cache.enabled&&index<128&&s.len()<=256;
        if reuse{
            cache.next+=1;
            if let Some(item)=cache.entries.get(index).filter(|v|v.style==style&&v.label==s&&v.width==width&&v.height==height){
                unsafe{self.target.DrawTextLayout(point(rect.left,rect.top),&item.layout,self.ink(c,1.),D2D1_DRAW_TEXT_OPTIONS_CLIP);}
                return;
            }
        }
        let Ok(fmt)=self.format(size,bold,icon,align)else{return};
        let chars:Vec<u16>=s.encode_utf16().collect();
        if reuse&&index<=cache.entries.len(){
            if let Ok(layout)=unsafe{self.dw.CreateTextLayout(&chars,&fmt,width,height)}{
                unsafe{self.target.DrawTextLayout(point(rect.left,rect.top),&layout,self.ink(c,1.),D2D1_DRAW_TEXT_OPTIONS_CLIP);}
                let item=LayoutEntry{label:s.into(),style,width,height,layout};
                if index==cache.entries.len(){cache.entries.push(item);}else{cache.entries[index]=item;}
                return;
            }
        }
        unsafe{self.target.DrawText(&chars,&fmt,&rect,self.ink(c,1.),D2D1_DRAW_TEXT_OPTIONS_CLIP,DWRITE_MEASURING_MODE_NATURAL);}
    }
}
