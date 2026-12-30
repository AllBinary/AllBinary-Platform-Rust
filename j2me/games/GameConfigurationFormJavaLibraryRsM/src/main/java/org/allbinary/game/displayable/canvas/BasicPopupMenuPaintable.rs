//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::AndroidUtil::AndroidUtil;
use crate::org::allbinary::J2MEUtil::J2MEUtil;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::NullAnimationFactory::NullAnimationFactory;
use crate::org::allbinary::animation::vector::RectangleFilledAnimation::RectangleFilledAnimation;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::layer::SWTUtil::SWTUtil;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtil;
use crate::org::allbinary::graphics::draw::DrawVerticalStringUtil::DrawVerticalStringUtil;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureFactory::OpenGLFeatureFactory;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureUtil::OpenGLFeatureUtil;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::graphics::threed::SWTJOGLProcessor::SWTJOGLProcessor;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicPopupMenuPaintable {
    pub base: Paintable,
    pub basicSetColorUtil: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtilDyn>>>,
    pub drawStringUtil: Option<Rc<RefCell<DrawVerticalStringUtil>>>,
    pub label: String,
    pub foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>,
    pub myFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub rectangle: Option<Rc<RefCell<Rectangle>>>,
    pub BORDER: i32,
    pub heightOffset: i32,
    pub offset: i32,
    pub animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicPopupMenuPaintable
impl crate::java::lang::JavaCycles::JavaTrace for BasicPopupMenuPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicSetColorUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.drawStringUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.foregroundBasicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myFontProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rectangle, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterface, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicSetColorUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.drawStringUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.foregroundBasicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myFontProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rectangle);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterface);
    }
}

pub static BasicPopupMenuPaintable_NAME: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("MENU"));
impl UpdateMyFontInterface for BasicPopupMenuPaintable {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}

impl BasicPopupMenuPaintable {
    

    pub fn new_struct(mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(rectangle, backgroundBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base = Paintable::new_struct();
        this.basicSetColorUtil = BasicColorSetUtil::getInstance();
        this.drawStringUtil = DrawVerticalStringUtil::getInstance();
        this.myFontProcessor = UpdateMyFontProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>);
        this.foregroundBasicColor = foregroundBasicColor.clone();
        this.label = { let java_value = (BasicPopupMenuPaintable_NAME.with(Clone::clone)).clone(); java_value }.clone();
        this.rectangle = rectangle.clone();
        if ({ let java_value = J2MEUtil::isJ2ME(); java_value }) || J2MEUtil::isHTML() {
            this.animationInterface = { let java_value = (jcall!(NullAnimationFactory::getFactoryInstance()).getInstance(0)).clone(); java_value };
        } else {
            this.animationInterface = { let java_value = (RectangleFilledAnimation::new({ let java_argument = jcall!(this.rectangle).getWidth(); java_argument }, { let java_argument = jcall!(this.rectangle).getHeight(); java_argument }, { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).TRANSPARENT_GREY.clone(); java_field }).clone(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>)).clone(); java_value };
        }
        { let java_arguments = (rectangle.clone(),); this.init(java_arguments.0) };
    }

    pub fn new(mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(rectangle, backgroundBasicColor, foregroundBasicColor);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut isOpenGL: bool = { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(OpenGLFeatureFactory::getInstance()).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isDefault(java_arguments.0); java_result };
        jcall!(self.drawStringUtil).updateMeasurement(graphics.clone(), self.label.clone());
        let mut BORDER: i32 = 0;
        if J2MEUtil::isHTML() || isOpenGL {
            BORDER = { let java_value = (MyFontProcessor::defaultCharWidth(font.clone()) / 2).clone(); java_value };
        } else if ({ let java_value = AndroidUtil::isAndroid(); java_value }) || J2MEUtil::isJ2SE() || unsafe { crate::org::allbinary::game::layer::SWTUtil::SWTUtil_isSWT.clone() } {
            BORDER = { let java_value = (MyFontProcessor::defaultCharWidth(font.clone())).clone(); java_value };
        } else {
            BORDER = { let java_value = (MyFontProcessor::defaultCharWidth(font.clone()) * 2).clone(); java_value };
        }
        self.BORDER = BORDER.clone();
        self.heightOffset = { let java_value = (({ let java_value = jcall!(self.rectangle).getHeight(); java_value }) - (({ let java_value = crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()); java_value }) * (BasicPopupMenuPaintable_NAME.with(Clone::clone).chars().count() as i32))).clone(); java_value };
        if jcall!(OpenGLFeatureUtil::getInstance()).isAnyThreed() {
            self.heightOffset -= crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()) + 2;
            if AndroidUtil::isAndroid() {
                self.heightOffset = { let java_value = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone())).clone(); java_value };
            } else {
                self.heightOffset -= crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()) + 2;
            }
        }
        self.offset = { let java_value = ((self.heightOffset >> 1) + ((if jcall!(SWTJOGLProcessor::getInstance()).isJOGL() { 4 } else { 0 }))).clone(); java_value };
        self.myFontProcessor = { let java_value = (MyFontProcessor::getInstance()).clone(); java_value };
    }
    

    // throws Exception
    pub fn init(&mut self, mut rectangle: Option<Rc<RefCell<Rectangle>>>) {
        self.rectangle = rectangle.clone();
        let mut width: i32 = jcall!(self.rectangle).getWidth();
        let mut height: i32 = jcall!(self.rectangle).getHeight();
        if ({ let java_value = J2MEUtil::isJ2ME(); java_value }) || J2MEUtil::isHTML() {
        } else {
            let mut rectangleFilledAnimation: Option<Rc<RefCell<dyn crate::org::allbinary::animation::vector::RectangleFilledAnimation::RectangleFilledAnimationDyn>>> = (self.animationInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::animation::vector::RectangleFilledAnimation::RectangleFilledAnimationDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            jcall!(rectangleFilledAnimation).setWidth(width.clone());
            jcall!(rectangleFilledAnimation).setHeight(height.clone());
        }
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if self.myFontProcessor.as_ref().is_some_and(|current| { let processor = current.borrow(); let any: &dyn std::any::Any = &*processor; any.downcast_ref::<crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor>().and_then(|p| p.updateMeasurementProcessor.as_ref()).is_some_and(|target| crate::java::lang::JavaSelf::java_self_object_address(target.as_ptr() as *const () as usize) == crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))) }) { self.updateMeasurement(graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(self.rectangle).getPoint();
        let mut x: i32 = jcall!(point).getX();
        let mut y: i32 = jcall!(point).getY();
        let mut width: i32 = jcall!(self.rectangle).getWidth();
        let mut height: i32 = jcall!(self.rectangle).getHeight();
        jcall!(self.animationInterface).paintXY(graphics.clone(), x.clone(), y.clone());
        jcall!(self.basicSetColorUtil).setBasicColorP(graphics.clone(), self.foregroundBasicColor.clone());
        jcall!(self.drawStringUtil).paintVerticle(graphics.clone(), self.label.clone(), x + self.BORDER, y + self.offset, 0);
        jcall!(graphics).drawRect(x.clone(), y.clone(), width.clone(), height.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicPopupMenuPaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicPopupMenuPaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Paintable::default_struct(),
            basicSetColorUtil: None,
            drawStringUtil: None,
            label: String::new(),
            foregroundBasicColor: None,
            myFontProcessor: None,
            rectangle: None,
            BORDER: 0,
            heightOffset: 0,
            offset: 0,
            animationInterface: None,
        }
    }
}
impl std::ops::Deref for BasicPopupMenuPaintable {
    type Target = Paintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicPopupMenuPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for BasicPopupMenuPaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for BasicPopupMenuPaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


