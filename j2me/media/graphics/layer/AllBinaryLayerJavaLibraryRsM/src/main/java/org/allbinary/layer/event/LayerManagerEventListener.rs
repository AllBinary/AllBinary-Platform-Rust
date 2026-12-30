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
// package org.allbinary.layer.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::java::lang::Exception::*;
use super::LayerManagerEventListenerInterface::LayerManagerEventListenerInterface;
use super::LayerManagerEvent::LayerManagerEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerManagerEventListener {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LayerManagerEventListener
impl crate::java::lang::JavaCycles::JavaTrace for LayerManagerEventListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

impl LayerManagerEventListenerInterface for LayerManagerEventListener {
    fn onCreateLayerManagerEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>) { Self::onCreateLayerManagerEvent(self, layerManagerEvent) }
    fn onDeleteLayerManagerEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>) { Self::onDeleteLayerManagerEvent(self, layerManagerEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for LayerManagerEventListener {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl LayerManagerEventListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
    }
    

    // throws Exception
    pub fn onCreateLayerManagerEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>) {
    }
    

    // throws Exception
    pub fn onDeleteLayerManagerEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn LayerManagerEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn LayerManagerEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::event::LayerManagerEventListenerInterface::LayerManagerEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " LayerManagerEventListener ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::event::LayerManagerEventListener::LayerManagerEventListenerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::event::LayerManagerEventListener::LayerManagerEventListenerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait LayerManagerEventListenerDyn: std::any::Any {
    fn as_LayerManagerEventListener(&self) -> &LayerManagerEventListener;
    fn as_LayerManagerEventListener_mut(&mut self) -> &mut LayerManagerEventListener;
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { LayerManagerEventListener::onEvent(self.as_LayerManagerEventListener_mut(), eventObject) }
    fn onCreateLayerManagerEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>) { LayerManagerEventListener::onCreateLayerManagerEvent(self.as_LayerManagerEventListener_mut(), layerManagerEvent) }
    fn onDeleteLayerManagerEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>) { LayerManagerEventListener::onDeleteLayerManagerEvent(self.as_LayerManagerEventListener_mut(), layerManagerEvent) }
}
impl LayerManagerEventListenerDyn for LayerManagerEventListener {
    fn as_LayerManagerEventListener(&self) -> &LayerManagerEventListener { self }
    fn as_LayerManagerEventListener_mut(&mut self) -> &mut LayerManagerEventListener { self }
}


