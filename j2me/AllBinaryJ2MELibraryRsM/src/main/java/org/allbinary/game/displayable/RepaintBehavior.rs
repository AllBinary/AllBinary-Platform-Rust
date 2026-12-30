// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.game.displayable
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureFactory::OpenGLFeatureFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::thread::NullRunnable::NullRunnable;
use crate::java::lang::Thread::*;
use super::RepaintRunnable::RepaintRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RepaintBehavior {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub NAME: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RepaintBehavior
impl crate::java::lang::JavaCycles::JavaTrace for RepaintBehavior {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static RepaintBehavior_instance: crate::JavaStatic<Option<Rc<RefCell<dyn RepaintBehaviorDyn>>>> = crate::JavaStatic::new(|| RepaintBehavior::new().map(|reference| reference as Rc<RefCell<dyn RepaintBehaviorDyn>>));

impl RepaintBehavior {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            NAME: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.NAME = String::from("RepaintBehavior");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn RepaintBehaviorDyn>>> {
        return RepaintBehavior_instance.with(Clone::clone).clone();
    }
    

    pub fn repaint(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>) {
    }
    

    pub fn onChangeRepaint(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>) {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>> = OpenGLFeatureFactory::getInstance();
        if jcall!(features).isFeature(({ let java_field = jcall!(openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton::processOnReference((DisplayInfoSingleton::getInstance()).clone());
        } else {
            let mut thread: Option<Rc<RefCell<Thread>>> = Thread::new2(RepaintRunnable::new(canvas.clone()), self.NAME.clone());
            jcall!(thread).start();
        }
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            NAME: String::new(),
        }
    }
}
pub trait RepaintBehaviorDyn: std::any::Any {
    fn as_RepaintBehavior(&self) -> &RepaintBehavior;
    fn as_RepaintBehavior_mut(&mut self) -> &mut RepaintBehavior;
    fn repaint(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>) { RepaintBehavior::repaint(self.as_RepaintBehavior_mut(), canvas) }
    fn onChangeRepaint(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>) { RepaintBehavior::onChangeRepaint(self.as_RepaintBehavior_mut(), canvas) }
}
impl RepaintBehaviorDyn for RepaintBehavior {
    fn as_RepaintBehavior(&self) -> &RepaintBehavior { self }
    fn as_RepaintBehavior_mut(&mut self) -> &mut RepaintBehavior { self }
}


