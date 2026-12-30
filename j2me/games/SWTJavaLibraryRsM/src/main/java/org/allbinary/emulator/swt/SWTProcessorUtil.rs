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
// package org.allbinary.emulator.swt
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::SWTProcessor::SWTProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SWTProcessorUtil {
    pub swtProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::emulator::swt::SWTProcessor::SWTProcessorDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SWTProcessorUtil
impl crate::java::lang::JavaCycles::JavaTrace for SWTProcessorUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.swtProcessor, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.swtProcessor);
    }
}

pub static SWTProcessorUtil_instance: crate::JavaStatic<Option<Rc<RefCell<SWTProcessorUtil>>>> = crate::JavaStatic::new(|| SWTProcessorUtil::new());

impl SWTProcessorUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            swtProcessor: None,
        };
        this.swtProcessor = SWTProcessor::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<SWTProcessorUtil>>> {
        return SWTProcessorUtil_instance.with(Clone::clone).clone();
    }
}

