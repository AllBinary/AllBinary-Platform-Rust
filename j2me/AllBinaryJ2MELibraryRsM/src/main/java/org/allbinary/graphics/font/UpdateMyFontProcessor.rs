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
// package org.allbinary.graphics.font
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use super::MyFontProcessor::MyFontProcessor;
use super::UpdateMyFontInterface::UpdateMyFontInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct UpdateMyFontProcessor {
    pub base: MyFontProcessor,
    pub updateMeasurementProcessor: Option<Rc<RefCell<dyn UpdateMyFontInterface>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of UpdateMyFontProcessor
impl crate::java::lang::JavaCycles::JavaTrace for UpdateMyFontProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.updateMeasurementProcessor, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.updateMeasurementProcessor);
    }
}


impl UpdateMyFontProcessor {
    

    pub fn new_struct(mut keyValueDrawCharArray: Option<Rc<RefCell<dyn UpdateMyFontInterface>>>) -> Self {
        let mut this = Self {
            base: MyFontProcessor::new_struct(),
            updateMeasurementProcessor: None,
        };
        this.updateMeasurementProcessor = keyValueDrawCharArray.clone();
        this
    }

    pub fn new(mut keyValueDrawCharArray: Option<Rc<RefCell<dyn UpdateMyFontInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(keyValueDrawCharArray)))))
    }
    

    pub fn process(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.updateMeasurementProcessor).updateMeasurement(graphics.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " UpdateMyFontProcessor MyFontProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " UpdateMyFontProcessor MyFontProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: MyFontProcessor::default_struct(),
            updateMeasurementProcessor: None,
        }
    }
}
impl std::ops::Deref for UpdateMyFontProcessor {
    type Target = MyFontProcessor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for UpdateMyFontProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn for UpdateMyFontProcessor {
    fn as_MyFontProcessor(&self) -> &crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor { &self.base }
    fn as_MyFontProcessor_mut(&mut self) -> &mut crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor { &mut self.base }
    fn process(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::process(self, graphics) }
}


