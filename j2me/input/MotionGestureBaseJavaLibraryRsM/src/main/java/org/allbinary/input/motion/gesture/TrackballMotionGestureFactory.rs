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
// package org.allbinary.input.motion.gesture
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::InputFactory::InputFactory;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use super::MotionGestureInput::MotionGestureInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TrackballMotionGestureFactory {
    pub LEFT: Option<Rc<RefCell<MotionGestureInput>>>,
    pub RIGHT: Option<Rc<RefCell<MotionGestureInput>>>,
    pub UP: Option<Rc<RefCell<MotionGestureInput>>>,
    pub DOWN: Option<Rc<RefCell<MotionGestureInput>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TrackballMotionGestureFactory
impl crate::java::lang::JavaCycles::JavaTrace for TrackballMotionGestureFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DOWN, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DOWN);
    }
}

pub static mut TrackballMotionGestureFactory_instance: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());

impl TrackballMotionGestureFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TrackballMotionGestureFactory>>> {
        if match (&unsafe { TrackballMotionGestureFactory_instance.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *TrackballMotionGestureFactory_instance = crate::java_into_object(TrackballMotionGestureFactory::new()) };
        }
        return { let java_object = (unsafe { TrackballMotionGestureFactory_instance.clone() }).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<TrackballMotionGestureFactory>>>>().expect("ClassCastException").clone()) };
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            LEFT: None,
            RIGHT: None,
            UP: None,
            DOWN: None,
        };
        let mut MAX: i32 = ({ let java_field = jcall!(InputFactory::getInstance()).MAX.clone(); java_field }).clone();
        this.LEFT = MotionGestureInput::new(MAX - 26, String::from("L Trackball"));
        this.RIGHT = MotionGestureInput::new(MAX - 27, String::from("R Trackball"));
        this.UP = MotionGestureInput::new(MAX - 28, String::from("Up Trackball"));
        this.DOWN = MotionGestureInput::new(MAX - 29, String::from("D Trackball"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}

