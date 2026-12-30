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
// package org.allbinary.game.layer.hud.basic
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureUtil::OpenGLFeatureUtil;
use crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::logic::math::MathUtil::MathUtil;
use crate::org::allbinary::logic::math::PrimitiveLongSingleton::PrimitiveLongSingleton;
use crate::org::allbinary::logic::math::PrimitiveLongUtil::PrimitiveLongUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VelocityWidget {
    pub base: BasicHud,
    pub KILOMETERS_PER_HOUR_STR: Vec<char>,
    pub totalChars: i32,
    pub velocity: i32,
    pub maxVelocity: i32,
    pub string: Vec<char>,
    pub totalDigits: i32,
    pub powerOfTenVelocity: i32,
    pub primitiveLongUtil: Option<Rc<RefCell<PrimitiveLongUtil>>>,
    pub offset: i32,
    pub offset2: i32,
}


impl VelocityWidget {
    

    pub fn new_struct(mut powerOfTenVelocity: i32, mut location: i32, mut direction: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(powerOfTenVelocity, location, direction, basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut powerOfTenVelocity: i32, mut location: i32, mut direction: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(location.clone(), direction.clone(), 2, basicColor.clone());
        this.KILOMETERS_PER_HOUR_STR = vec![' ', 'k', 'm', '/', 'h'];
        this.totalChars = (this.KILOMETERS_PER_HOUR_STR.len() as i32).clone();
        this.string = ({ let java_field = jcall!(PrimitiveLongSingleton::getInstance()).ZERO.clone(); java_field }).clone();
        this.totalDigits = 1;
        this.offset = 0;
        this.offset2 = 0;
        // super(...) is in the struct literal above
        this.powerOfTenVelocity = powerOfTenVelocity.clone();
        this.maxVelocity = powerOfTenVelocity.clone();
        this.velocity = 0;
        this.primitiveLongUtil = { let java_value = (PrimitiveLongUtil::createPowerOfTen(powerOfTenVelocity.clone())).clone(); java_value };
        this.updateMaxHeight = 14;
    }

    pub fn new(mut powerOfTenVelocity: i32, mut location: i32, mut direction: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(powerOfTenVelocity, location, direction, basicColor);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        self.updateMaxWidth = { let java_value = (({ let java_value = { let java_arguments = (); crate::javax::microedition::lcdui::Font::FontDyn::getSize(jcall!(font)) }; java_value }) * (5 + jcall!(MathUtil::getInstance()).getTotalDigits(self.powerOfTenVelocity.clone()) + 1)).clone(); java_value };
        { let java_arguments = (graphics.clone(),); self.base.updateMeasurement(java_arguments.0) };
        self.offset = { let java_value = (({ let java_value = MyFontProcessor::defaultStringWidth(font.clone(), { let java_argument = jcall!(self.primitiveLongUtil).getMaxDigits(); java_argument }); java_value }) + MyFontProcessor::defaultStringWidth(font.clone(), 2)).clone(); java_value };
        self.offset2 = { let java_value = (({ let java_value = self.offset - MyFontProcessor::defaultStringWidth(font.clone(), self.totalDigits.clone()); java_value }) - MyFontProcessor::defaultStringWidth(font.clone(), 2)).clone(); java_value };
    }
    

    pub fn get(&mut self) -> i32 {
        return self.velocity.clone();
    }
    

    pub fn add(&mut self, mut value: i32) {
        { let java_arguments = (self.velocity + value,); self.set(java_arguments.0) };
    }
    

    pub fn set(&mut self, mut value: i32) {
        let mut lastVelocity: i32 = self.velocity.clone();
        self.velocity = value.clone();
        if self.velocity > self.maxVelocity {
            self.velocity = 0;
        }
        if lastVelocity != self.velocity {
            self.string = { let java_value = (jcall!(self.primitiveLongUtil).getCharArray(self.velocity * 18)).clone(); java_value };
            if jcall!(OpenGLFeatureUtil::getInstance()).isAnyThreed() {
                self.totalDigits = { let java_value = (jcall!(self.primitiveLongUtil).getCurrentTotalDigits() + 1).clone(); java_value };
            } else {
                self.totalDigits = { let java_value = (jcall!(self.primitiveLongUtil).getCurrentTotalDigits()).clone(); java_value };
            }
            self.myFontProcessor = { let java_value = (self.updateMyFontProcessor).clone(); java_value }.clone();
        }
    }
    

    pub fn reduce(&mut self, mut value: i32) {
        { let java_arguments = (self.velocity - value,); self.set(java_arguments.0) };
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(), self.string.clone(), 0, self.totalDigits.clone(), self.KILOMETERS_PER_HOUR_STR.clone(), 0, self.totalChars.clone(), self.offset2.clone(), self.offset.clone(),); self.base.paintDXY(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5, java_arguments.6, java_arguments.7, java_arguments.8) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " VelocityWidget BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " VelocityWidget BasicHud ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicHud::default_struct(),
            KILOMETERS_PER_HOUR_STR: Vec::new(),
            totalChars: 0,
            velocity: 0,
            maxVelocity: 0,
            string: Vec::new(),
            totalDigits: 0,
            powerOfTenVelocity: 0,
            primitiveLongUtil: None,
            offset: 0,
            offset2: 0,
        }
    }
}
impl std::ops::Deref for VelocityWidget {
    type Target = BasicHud;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for VelocityWidget {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::graphics::hud::BasicHud::BasicHudDyn for VelocityWidget {
    fn as_BasicHud(&self) -> &crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &self.base }
    fn as_BasicHud_mut(&mut self) -> &mut crate::org::allbinary::game::graphics::hud::BasicHud::BasicHud { &mut self.base }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for VelocityWidget {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}


