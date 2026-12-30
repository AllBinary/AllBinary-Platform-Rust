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
// package org.allbinary.input.motion
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct CompleteMotionGestureInputToGameMotionGestureInput {
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CompleteMotionGestureInputToGameMotionGestureInput
impl crate::java::lang::JavaCycles::JavaTrace for CompleteMotionGestureInputToGameMotionGestureInput {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}

pub static CompleteMotionGestureInputToGameMotionGestureInput_instance: crate::JavaStatic<Option<Rc<RefCell<CompleteMotionGestureInputToGameMotionGestureInput>>>> = crate::JavaStatic::new(|| CompleteMotionGestureInputToGameMotionGestureInput::new());

impl CompleteMotionGestureInputToGameMotionGestureInput {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            commonStrings: None,
        };
        this.commonStrings = CommonStrings::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<CompleteMotionGestureInputToGameMotionGestureInput>>> {
        return CompleteMotionGestureInputToGameMotionGestureInput_instance.with(Clone::clone).clone();
    }
    

    pub fn init(&mut self) {
        PreLogUtil::put(String::from("No Touch Button = No Compound Motion Gestures"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone());
    }
}

