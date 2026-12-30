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
// package org.allbinary.input.motion.gesture.observer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::InputFactory::InputFactory;
use crate::org::allbinary::input::motion::gesture::MotionGestureInput::MotionGestureInput;
use crate::org::allbinary::input::motion::gesture::TouchMotionGestureFactory::TouchMotionGestureFactory;
use crate::org::allbinary::logic::util::event::AllBinaryEventCircularPool::AllBinaryEventCircularPool;
use crate::java::lang::Exception::*;
use super::MotionEventFactory::MotionEventFactory;
use super::MotionGestureEvent::MotionGestureEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MotionEventCircularPool {
    pub MIN: i32,
    pub eventPool: Option<Rc<RefCell<AllBinaryEventCircularPool>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MotionEventCircularPool
impl crate::java::lang::JavaCycles::JavaTrace for MotionEventCircularPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.eventPool, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.eventPool);
    }
}


impl MotionEventCircularPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn createPool(mut id: i32) -> Option<Rc<RefCell<MotionEventCircularPool>>> {
        return MotionEventCircularPool::new(id.clone());
    }
    

    pub fn new_struct(mut id: i32) -> Self {
        let mut this = Self {
            MIN: 0,
            eventPool: None,
        };
        this.MIN = jcall!(({ let java_field = jcall!(TouchMotionGestureFactory::getInstance()).LAST_MOTION.clone(); java_field })).getId();
        this.eventPool = AllBinaryEventCircularPool::new({ let java_argument = (({ let java_field = jcall!(InputFactory::getInstance()).MAX.clone(); java_field }) - 1) - this.MIN; java_argument });
        jcall!(this.eventPool).initAllBinaryEventCircularPool(MotionEventFactory::new(crate::java_into_object(this.eventPool.clone()), id.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObjectFactoryInterface::AllBinaryEventObjectFactoryInterface>>));
        this
    }

    pub fn new(mut id: i32) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(id))))
    }
    

    // throws Exception
    // synchronized
    pub fn getInstance(&mut self, mut motionGestureInput: Option<Rc<RefCell<MotionGestureInput>>>) -> Option<Rc<RefCell<MotionGestureEvent>>> {
        return { let java_object = ({ let java_receiver = self.eventPool.clone(); let java_arguments = (jcall!(motionGestureInput).getId() - self.MIN,); let java_result = jcall!(java_receiver).getInstance(java_arguments.0); java_result }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<MotionGestureEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<MotionGestureEvent>>>>().expect("ClassCastException").clone() }) };
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            MIN: 0,
            eventPool: None,
        }
    }
}

