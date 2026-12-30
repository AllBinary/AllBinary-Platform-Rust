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
// package org.allbinary.game.paint
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::Anchor::Anchor;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//J2SEForJ2ME
pub struct AboutPaintable {
    pub base: Paintable,
    pub displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>>,
    pub ABOUT: String,
    pub info: Vec<String>,
    pub developers: Vec<String>,
    pub paintableArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>>,
    pub myFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub charHeight: i32,
    pub aboutBeginWidth: i32,
    pub infoBeginWidth: Vec<i32>,
    pub developersBeginWidth: Vec<i32>,
    pub anchor: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AboutPaintable
impl crate::java::lang::JavaCycles::JavaTrace for AboutPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.displayInfoSingleton, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.paintableArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myFontProcessor, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.displayInfoSingleton);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.paintableArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myFontProcessor);
    }
}

impl UpdateMyFontInterface for AboutPaintable {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}

impl AboutPaintable {
    

    pub fn getInstance(mut info: Vec<String>, mut developers: Vec<String>) -> Option<Rc<RefCell<AboutPaintable>>> {
        return AboutPaintable::new(info.clone(), developers.clone());
    }
    

    pub fn new_struct(mut info: Vec<String>, mut developers: Vec<String>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(info, developers);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut info: Vec<String>, mut developers: Vec<String>) {
        let this: &mut Self = self;
    this.base = Paintable::new_struct();
        this.displayInfoSingleton = DisplayInfoSingleton::getInstance();
        this.ABOUT = ({ let java_field = jcall!(CanvasStrings::getInstance()).ABOUT.clone(); java_field }).clone();
        this.paintableArray = vec![crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))];
        this.myFontProcessor = UpdateMyFontProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>);
        this.anchor = unsafe { crate::org::allbinary::graphics::Anchor::Anchor_TOP_LEFT.clone() }.clone();
        this.info = info.clone();
        this.infoBeginWidth = { let java_value = (vec![0; ((this.info.len() as i32)) as usize]).clone(); java_value };
        this.developers = developers.clone();
        this.developersBeginWidth = { let java_value = (vec![0; ((this.developers.len() as i32)) as usize]).clone(); java_value };
    }

    pub fn new(mut info: Vec<String>, mut developers: Vec<String>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(info, developers);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        self.charHeight = { let java_value = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone())).clone(); java_value };
        self.aboutBeginWidth = { let java_value = ((crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), self.ABOUT.clone()) >> 1)).clone(); java_value };
        let mut infoSize: i32 = (self.info.len() as i32).clone();
        for index in (0..infoSize) {
            { let java_index = (index) as usize; self.infoBeginWidth[java_index] = (crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), self.info[(index) as usize].clone()) >> 1); };
        }
        let mut size: i32 = (self.developers.len() as i32).clone();
        for index in (0..size) {
            { let java_index = (index) as usize; self.developersBeginWidth[java_index] = (crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), self.developers[(index) as usize].clone()) >> 1); };
        }
        self.myFontProcessor = { let java_value = (MyFontProcessor::getInstance()).clone(); java_value };
    }
    

    pub fn getPaintableArrayInstance(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>> {
        return self.paintableArray.clone();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if self.myFontProcessor.as_ref().is_some_and(|current| { let processor = current.borrow(); let any: &dyn std::any::Any = &*processor; any.downcast_ref::<crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor>().and_then(|p| p.updateMeasurementProcessor.as_ref()).is_some_and(|target| crate::java::lang::JavaSelf::java_self_object_address(target.as_ptr() as *const () as usize) == crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))) }) { self.updateMeasurement(graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        let mut halfWidth: i32 = jcall!(self.displayInfoSingleton).getLastHalfWidth();
        jcall!(graphics).drawString(self.ABOUT.clone(), halfWidth - self.aboutBeginWidth, 2 * self.charHeight, self.anchor.clone());
        let mut infoSize: i32 = (self.info.len() as i32).clone();
        for index in (0..infoSize) {
            jcall!(graphics).drawString(self.info[(index) as usize].clone(), halfWidth - self.infoBeginWidth[(index) as usize], (4 + index) * self.charHeight, self.anchor.clone());
        }
        let mut size: i32 = (self.developers.len() as i32).clone();
        for index in (0..size) {
            jcall!(graphics).drawString(self.developers[(index) as usize].clone(), halfWidth - self.developersBeginWidth[(index) as usize], (5 + infoSize + index) * self.charHeight, self.anchor.clone());
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AboutPaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AboutPaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Paintable::default_struct(),
            displayInfoSingleton: None,
            ABOUT: String::new(),
            info: Vec::new(),
            developers: Vec::new(),
            paintableArray: Vec::new(),
            myFontProcessor: None,
            charHeight: 0,
            aboutBeginWidth: 0,
            infoBeginWidth: Vec::new(),
            developersBeginWidth: Vec::new(),
            anchor: 0,
        }
    }
}
impl std::ops::Deref for AboutPaintable {
    type Target = Paintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AboutPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for AboutPaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for AboutPaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


