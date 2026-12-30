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
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::RectangleFactory::RectangleFactory;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureFactory::OpenGLFeatureFactory;
use crate::org::allbinary::graphics::threed::SWTJOGLProcessor::SWTJOGLProcessor;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MyFormUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub popupMenuRectangle: Option<Rc<RefCell<Rectangle>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MyFormUtil
impl crate::java::lang::JavaCycles::JavaTrace for MyFormUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.popupMenuRectangle, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.popupMenuRectangle);
    }
}

pub static MyFormUtil_instance: crate::JavaStatic<Option<Rc<RefCell<MyFormUtil>>>> = crate::JavaStatic::new(|| MyFormUtil::new());

impl MyFormUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            popupMenuRectangle: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.popupMenuRectangle = crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_SINGLETON.with(Clone::clone).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<MyFormUtil>>> {
        return MyFormUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut isOpenGL: bool = { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(OpenGLFeatureFactory::getInstance()).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isDefault(java_arguments.0); java_result };
        let mut TOTAL_CHAR_WIDTH: i32 = (if jcall!(SWTJOGLProcessor::getInstance()).isJOGL() && isOpenGL { 2 } else { 3 });
        let mut width: i32 = MyFontProcessor::defaultStringWidth(font.clone(), TOTAL_CHAR_WIDTH.clone());
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        if jcall!(displayInfo).getLastHeight() < 320 {
            self.popupMenuRectangle = { let java_value = (Rectangle::new({ let java_argument = jcall!(pointFactory).createXY(0, 25); java_argument }, width.clone(), { let java_argument = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()) * 4) + 2; java_argument })).clone(); java_value };
        } else {
            self.popupMenuRectangle = { let java_value = (Rectangle::new({ let java_argument = { let java_receiver = pointFactory.clone(); let java_arguments = (0, jcall!(displayInfo).getLastHalfHeight() - 70,); let java_result = jcall!(java_receiver).createXY(java_arguments.0, java_arguments.1); java_result }; java_argument }, width.clone(), { let java_argument = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()) * 5).clone(); java_argument })).clone(); java_value };
        }
    }
    

    pub fn getPopupMenuRectangle(&mut self) -> Option<Rc<RefCell<Rectangle>>> {
        return self.popupMenuRectangle.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            popupMenuRectangle: None,
        }
    }
}

