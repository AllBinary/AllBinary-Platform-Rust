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
// package org.allbinary.game.physics.velocity
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::VelocityBehaviorBase::VelocityBehaviorBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NoDragVelocityBehavior {
    pub base: VelocityBehaviorBase,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NoDragVelocityBehavior
impl crate::java::lang::JavaCycles::JavaTrace for NoDragVelocityBehavior {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static NoDragVelocityBehavior_instance: crate::JavaStatic<Option<Rc<RefCell<NoDragVelocityBehavior>>>> = crate::JavaStatic::new(|| NoDragVelocityBehavior::new());

impl NoDragVelocityBehavior {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: VelocityBehaviorBase::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}
impl std::ops::Deref for NoDragVelocityBehavior {
    type Target = VelocityBehaviorBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NoDragVelocityBehavior {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::physics::velocity::VelocityBehaviorBase::VelocityBehaviorBaseDyn for NoDragVelocityBehavior {
    fn as_VelocityBehaviorBase(&self) -> &crate::org::allbinary::game::physics::velocity::VelocityBehaviorBase::VelocityBehaviorBase { &self.base }
    fn as_VelocityBehaviorBase_mut(&mut self) -> &mut crate::org::allbinary::game::physics::velocity::VelocityBehaviorBase::VelocityBehaviorBase { &mut self.base }
}


