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
// package org.allbinary.media
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::AllBinaryVibrationME::AllBinaryVibrationME;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryNoVibration {
    pub base: AllBinaryVibrationME,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryNoVibration
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryNoVibration {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static mut AllBinaryNoVibration_NO_VIBRATION: std::cell::LazyCell<Option<Rc<RefCell<dyn crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn>>>> = std::cell::LazyCell::new(|| AllBinaryNoVibration::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn>>));

impl AllBinaryNoVibration {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: AllBinaryVibrationME::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn vibrate(&mut self, mut duration: i32, mut r#type: i32, mut volume: i32) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryNoVibration AllBinaryVibrationME ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryNoVibration AllBinaryVibrationME ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn>>));
        }
        this
    }
}
impl std::ops::Deref for AllBinaryNoVibration {
    type Target = AllBinaryVibrationME;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryNoVibration {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationMEDyn for AllBinaryNoVibration {
    fn as_AllBinaryVibrationME(&self) -> &crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationME { &self.base }
    fn as_AllBinaryVibrationME_mut(&mut self) -> &mut crate::org::allbinary::media::AllBinaryVibrationME::AllBinaryVibrationME { &mut self.base }
    fn vibrate(&mut self, mut duration: i32, mut r#type: i32, mut volume: i32) { Self::vibrate(self, duration, r#type, volume) }
}


