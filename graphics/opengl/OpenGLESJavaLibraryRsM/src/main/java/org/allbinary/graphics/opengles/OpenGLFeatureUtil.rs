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
// package org.allbinary.graphics.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use super::OpenGLConfiguration::OpenGLConfiguration;
use super::OpenGLFeatureFactory::OpenGLFeatureFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct OpenGLFeatureUtil {
    pub anyThreed: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLFeatureUtil
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLFeatureUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static OpenGLFeatureUtil_instance: crate::JavaStatic<Option<Rc<RefCell<OpenGLFeatureUtil>>>> = crate::JavaStatic::new(|| OpenGLFeatureUtil::new());

impl OpenGLFeatureUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<OpenGLFeatureUtil>>> {
        return OpenGLFeatureUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            anyThreed: false,
        };
        let mut openGLConfiguration: Option<Rc<RefCell<OpenGLConfiguration>>> = OpenGLConfiguration::getInstance();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>> = OpenGLFeatureFactory::getInstance();
        this.anyThreed = { let java_value = (jcall!(openGLConfiguration).isOpenGL() && (jcall!(features).isFeature(({ let java_field = jcall!(openGLFeatureFactory).OPENGL_2D_AND_3D.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) || jcall!(features).isFeature(({ let java_field = jcall!(openGLFeatureFactory).OPENGL_3D.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)))).clone(); java_value };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn isAnyThreed(&mut self) -> bool {
        return self.anyThreed.clone();
    }
}

