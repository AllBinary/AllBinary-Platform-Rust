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
// package org.allbinary.game.tracking
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::logic::util::event::AllBinaryEventCircularPool::AllBinaryEventCircularPool;
use crate::java::lang::Exception::*;
use super::TrackingEventFactory::TrackingEventFactory;
use super::TrackingEvent::TrackingEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TrackingEventCircularStaticPool {
    pub EVENT_POOL: Option<Rc<RefCell<AllBinaryEventCircularPool>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TrackingEventCircularStaticPool
impl crate::java::lang::JavaCycles::JavaTrace for TrackingEventCircularStaticPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.EVENT_POOL, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.EVENT_POOL);
    }
}

pub static mut TrackingEventCircularStaticPool_instance: std::cell::LazyCell<Option<Rc<RefCell<TrackingEventCircularStaticPool>>>> = std::cell::LazyCell::new(|| TrackingEventCircularStaticPool::new());

impl TrackingEventCircularStaticPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            EVENT_POOL: None,
        };
        this.EVENT_POOL = AllBinaryEventCircularPool::new(20);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TrackingEventCircularStaticPool>>> {
        return unsafe { TrackingEventCircularStaticPool_instance.clone() }.clone();
    }
    

    pub fn init(&mut self) {
        jcall!(self.EVENT_POOL).initAllBinaryEventCircularPool(TrackingEventFactory::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObjectFactoryInterface::AllBinaryEventObjectFactoryInterface>>));
    }
    

    // throws Exception
    // synchronized
    pub fn getNextInstance(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<TrackingEvent>>> {
        let mut trackingEvent: Option<Rc<RefCell<TrackingEvent>>> = { let java_object = (jcall!(self.EVENT_POOL).getNextInstance()).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<TrackingEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<TrackingEvent>>>>().expect("ClassCastException").clone() }) };
        jcall!(trackingEvent).setLayerInterfaceForCircularStaticPool(layerInterface.clone());
        return trackingEvent.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            EVENT_POOL: None,
        }
    }
}

