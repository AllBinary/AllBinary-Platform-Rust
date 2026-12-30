// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
use super::OpenGLProcessor::OpenGLProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct OrthogonalLightingOpenGLProcessorFactory {
    pub sceneLightingOrthogonalModeOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
    pub sceneLightsOrthogonalModeOpenGLProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::opengles::OpenGLProcessor::OpenGLProcessorDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OrthogonalLightingOpenGLProcessorFactory
impl crate::java::lang::JavaCycles::JavaTrace for OrthogonalLightingOpenGLProcessorFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.sceneLightingOrthogonalModeOpenGLProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.sceneLightsOrthogonalModeOpenGLProcessor, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.sceneLightingOrthogonalModeOpenGLProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.sceneLightsOrthogonalModeOpenGLProcessor);
    }
}

pub static OrthogonalLightingOpenGLProcessorFactory_instance: crate::JavaStatic<Option<Rc<RefCell<OrthogonalLightingOpenGLProcessorFactory>>>> = crate::JavaStatic::new(|| OrthogonalLightingOpenGLProcessorFactory::new());

impl OrthogonalLightingOpenGLProcessorFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            sceneLightingOrthogonalModeOpenGLProcessor: None,
            sceneLightsOrthogonalModeOpenGLProcessor: None,
        };
        this.sceneLightingOrthogonalModeOpenGLProcessor = NullOpenGLProcessorFactory::NullOpenGLProcessorFactory::getInstance();
        this.sceneLightsOrthogonalModeOpenGLProcessor = NullOpenGLProcessorFactory::NullOpenGLProcessorFactory::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<OrthogonalLightingOpenGLProcessorFactory>>> {
        return OrthogonalLightingOpenGLProcessorFactory_instance.with(Clone::clone).clone();
    }
}

