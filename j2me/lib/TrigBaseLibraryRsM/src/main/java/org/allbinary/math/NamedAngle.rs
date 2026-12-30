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
// package org.allbinary.math
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::jsinterop::annotations::JsType;
use crate::jsinterop::annotations::JsProperty;
use crate::jsinterop::annotations::JsConstructor;
use super::Angle::Angle;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NamedAngle {
    pub base: Angle,
    pub name: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NamedAngle
impl crate::java::lang::JavaCycles::JavaTrace for NamedAngle {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl NamedAngle {
    

    pub fn new_struct(mut angle: i16, mut name: String) -> Self {
        let mut this = Self {
            base: Angle::new_struct(angle.clone()),
            name: String::new(),
        };
        // super(...) is in the struct literal above
        this.name = name.clone();
        this
    }

    pub fn new(mut angle: i16, mut name: String) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(angle, name)))))
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NamedAngle Angle ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::math::Angle::AngleDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " NamedAngle Angle ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::math::Angle::AngleDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Angle::default_struct(),
            name: String::new(),
        }
    }
}
impl std::ops::Deref for NamedAngle {
    type Target = Angle;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NamedAngle {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::math::Angle::AngleDyn for NamedAngle {
    fn as_Angle(&self) -> &crate::org::allbinary::math::Angle::Angle { &self.base }
    fn as_Angle_mut(&mut self) -> &mut crate::org::allbinary::math::Angle::Angle { &mut self.base }
}


