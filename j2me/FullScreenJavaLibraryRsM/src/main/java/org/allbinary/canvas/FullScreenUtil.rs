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
// package org.allbinary.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::MainFeatureFactory::MainFeatureFactory;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::java::lang::Exception::*;
use super::RunnableCanvas::RunnableCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct FullScreenUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of FullScreenUtil
impl crate::java::lang::JavaCycles::JavaTrace for FullScreenUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static FullScreenUtil_instance: crate::JavaStatic<Option<Rc<RefCell<FullScreenUtil>>>> = crate::JavaStatic::new(|| FullScreenUtil::new());

impl FullScreenUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<FullScreenUtil>>> {
        return FullScreenUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn initOnRun(&mut self, mut fullScreenInterface: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>) {
        jcall!(((fullScreenInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")))).as_RunnableCanvas_mut().waitOnNotify(0_i64.clone());
        if !crate::java::lang::JavaSelf::java_is_null(&(commandListener)) {
            self.init(fullScreenInterface.clone());
        }
    }
    

    pub fn init(&mut self, mut fullScreenInterface: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>) {
        let mut mainFeatureFactory: Option<Rc<RefCell<MainFeatureFactory>>> = MainFeatureFactory::getInstance();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if jcall!(features).isFeature(({ let java_field = jcall!(mainFeatureFactory).FULL_SCREEN.clone(); java_field }).clone()) {
            jcall!(fullScreenInterface).setFullScreenMode(true);
        } else {
            jcall!(fullScreenInterface).setFullScreenMode(false);
        }
    }
    

    pub fn isScreenChange(&mut self, mut isFullScreen: bool) -> bool {
        let mut mainFeatureFactory: Option<Rc<RefCell<MainFeatureFactory>>> = MainFeatureFactory::getInstance();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if jcall!(features).isFeature(({ let java_field = jcall!(mainFeatureFactory).FULL_SCREEN.clone(); java_field }).clone()) != isFullScreen {
            return true;
        }
        return false;
    }
    

    pub fn isScreenChangeCanvas(&mut self, mut fullScreenInterface: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>) -> bool {
        return { let java_arguments = (jcall!(fullScreenInterface).isFullScreenMode(),); self.isScreenChange(java_arguments.0) };
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

