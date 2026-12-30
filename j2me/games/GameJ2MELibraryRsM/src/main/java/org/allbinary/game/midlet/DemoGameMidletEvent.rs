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
// package org.allbinary.game.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use super::DemoGameMidletState::DemoGameMidletState;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DemoGameMidletEvent {
    pub base: AllBinaryEventObject,
    pub demoGameMidletState: Option<Rc<RefCell<DemoGameMidletState>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DemoGameMidletEvent
impl crate::java::lang::JavaCycles::JavaTrace for DemoGameMidletEvent {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.demoGameMidletState, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.demoGameMidletState);
    }
}


impl DemoGameMidletEvent {
    

    pub fn new_struct(mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut demoGameMidletState: Option<Rc<RefCell<DemoGameMidletState>>>) -> Self {
        let mut this = Self {
            base: AllBinaryEventObject::new_struct(crate::java_into_object(anyType.clone())),
            demoGameMidletState: None,
        };
        // super(...) is in the struct literal above
        this.demoGameMidletState = demoGameMidletState.clone();
        this
    }

    pub fn new(mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut demoGameMidletState: Option<Rc<RefCell<DemoGameMidletState>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(anyType, demoGameMidletState))))
    }
    

    pub fn init(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        self.setSource(anyType.clone());
    }
    

    pub fn setDemoGameMidletState(&mut self, mut demoGameMidletState: Option<Rc<RefCell<DemoGameMidletState>>>) {
        self.demoGameMidletState = demoGameMidletState.clone();
    }
    

    pub fn getDemoGameMidletState(&mut self) -> Option<Rc<RefCell<DemoGameMidletState>>> {
        return self.demoGameMidletState.clone();
    }
}
impl std::ops::Deref for DemoGameMidletEvent {
    type Target = AllBinaryEventObject;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DemoGameMidletEvent {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn for DemoGameMidletEvent {
    fn as_AllBinaryEventObject(&self) -> &crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &self.base }
    fn as_AllBinaryEventObject_mut(&mut self) -> &mut crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &mut self.base }
}


