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
// package org.allbinary.game.combat.destroy.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::logic::util::event::AllBinaryEventCircularPool::AllBinaryEventCircularPool;
use crate::java::lang::Exception::*;
use super::DestroyEventFactory::DestroyEventFactory;
use super::DestroyedEvent::DestroyedEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DestroyEventCircularStaticPool {
    pub EVENT_POOL: Option<Rc<RefCell<AllBinaryEventCircularPool>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DestroyEventCircularStaticPool
impl crate::java::lang::JavaCycles::JavaTrace for DestroyEventCircularStaticPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.EVENT_POOL, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.EVENT_POOL);
    }
}

pub static DestroyEventCircularStaticPool_instance: crate::JavaStatic<Option<Rc<RefCell<DestroyEventCircularStaticPool>>>> = crate::JavaStatic::new(|| DestroyEventCircularStaticPool::new());

impl DestroyEventCircularStaticPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<DestroyEventCircularStaticPool>>> {
        return DestroyEventCircularStaticPool_instance.with(Clone::clone).clone();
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
    

    pub fn init(&mut self, mut combatGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) {
        jcall!(self.EVENT_POOL).initAllBinaryEventCircularPool(DestroyEventFactory::new(combatGameCanvas.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObjectFactoryInterface::AllBinaryEventObjectFactoryInterface>>));
    }
    

    // throws Exception
    pub fn getInstanceForLayer(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<DestroyedEvent>>> {
        let mut destroyedEvent: Option<Rc<RefCell<DestroyedEvent>>> = { let java_object = (jcall!(self.EVENT_POOL).getNextInstance()).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<DestroyedEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<DestroyedEvent>>>>().expect("ClassCastException").clone() }) };
        jcall!(destroyedEvent).setLayerInterfaceForCircularStaticPool(layerInterface.clone());
        return destroyedEvent.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            EVENT_POOL: None,
        }
    }
}

