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
// package org.allbinary.game.ag.layer.hud.basic.time
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::logic::math::PrimitiveLongSingleton::PrimitiveLongSingleton;
use crate::java::lang::Exception::*;
use super::HudTimer::HudTimer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TimeHudWidget {
    pub base: BasicHud,
    pub TIME_STRING: String,
    pub TIME_CHAR_ARRAY: Vec<char>,
    pub offset: i32,
    pub string: Vec<char>,
    pub totalDigits: i32,
    pub timer: Option<Rc<RefCell<HudTimer>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TimeHudWidget
impl crate::java::lang::JavaCycles::JavaTrace for TimeHudWidget {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.timer, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.timer);
    }
}


impl TimeHudWidget {
    

    // throws Exception
    pub fn getInstance(mut location: i32, mut direction: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut timer: Option<Rc<RefCell<HudTimer>>>) -> Option<Rc<RefCell<TimeHudWidget>>> {
        return TimeHudWidget::new(location.clone(), direction.clone(), 2, basicColor.clone(), timer.clone());
    }
    

    pub fn new_struct(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut timer: Option<Rc<RefCell<HudTimer>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(location, direction, bufferZone, basicColor, timer);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut timer: Option<Rc<RefCell<HudTimer>>>) {
        let this: &mut Self = self;
    this.base.init_struct(location.clone(), direction.clone(), bufferZone.clone(), basicColor.clone());
        this.TIME_STRING = String::from("Time ");
        this.TIME_CHAR_ARRAY = vec!['T', 'i', 'm', 'e', ' '];
        this.string = ({ let java_field = jcall!(PrimitiveLongSingleton::getInstance()).ZERO.clone(); java_field }).clone();
        this.totalDigits = 1;
        // super(...) is in the struct literal above
        this.timer = timer.clone();
        this.set();
        this.updateMaxHeight = 14;
    }

    pub fn new(mut location: i32, mut direction: i32, mut bufferZone: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut timer: Option<Rc<RefCell<HudTimer>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(location, direction, bufferZone, basicColor, timer);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        self.updateMaxWidth = { let java_value = (jcall!(font).getSize() * 5).clone(); java_value };
        self.offset = { let java_value = (({ let java_value = crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), self.TIME_STRING.clone()); java_value }) + MyFontProcessor::defaultStringWidth(font.clone(), 3)).clone(); java_value };
        { let java_arguments = (graphics.clone(),); self.base.updateMeasurement(java_arguments.0) };
    }
    

    pub fn update(&mut self) {
        jcall!(self.timer).update();
        self.set();
    }
    

    pub fn set(&mut self) {
        self.string = { let java_value = (jcall!(self.timer).getTimeChars()).clone(); java_value };
        self.totalDigits = { let java_value = (jcall!(self.timer).getCurrentTotalDigits()).clone(); java_value };
    }
    

    pub fn getTimer(&mut self) -> Option<Rc<RefCell<HudTimer>>> {
        return self.timer.clone();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(), self.TIME_CHAR_ARRAY.clone(), 0, (self.TIME_CHAR_ARRAY.len() as i32).clone(), self.string.clone(), 0, self.totalDigits.clone(), self.offset.clone(),); self.base.paintDX(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5, java_arguments.6, java_arguments.7) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TimeHudWidget BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TimeHudWidget BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicHud::default_struct(),
            TIME_STRING: String::new(),
            TIME_CHAR_ARRAY: Vec::new(),
            offset: 0,
            string: Vec::new(),
            totalDigits: 0,
            timer: None,
        }
    }
}
impl std::ops::Deref for TimeHudWidget {
    type Target = BasicHud;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TimeHudWidget {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn for TimeHudWidget {
    fn as_BasicHud(&self) -> &crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &self.base }
    fn as_BasicHud_mut(&mut self) -> &mut crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &mut self.base }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for TimeHudWidget {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}


