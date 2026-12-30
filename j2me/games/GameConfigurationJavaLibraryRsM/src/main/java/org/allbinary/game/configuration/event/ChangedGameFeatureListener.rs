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
// package org.allbinary.game.configuration.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::GameConfiguration::GameConfiguration;
use super::BaseChangedGameFeatureListener::BaseChangedGameFeatureListener;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ChangedGameFeatureListener {
    pub base: BaseChangedGameFeatureListener,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ChangedGameFeatureListener
impl crate::java::lang::JavaCycles::JavaTrace for ChangedGameFeatureListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static ChangedGameFeatureListener_gameFeatureListener: crate::JavaStatic<Option<Rc<RefCell<ChangedGameFeatureListener>>>> = crate::JavaStatic::new(|| ChangedGameFeatureListener::new());
impl crate::org::allbinary::game::configuration::event::GameFeatureListenerInterface::GameFeatureListenerInterface for ChangedGameFeatureListener {
    fn onGameFeatureChange(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::configuration::event::GameFeatureEvent::GameFeatureEvent>>>) { crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListener::onGameFeatureChange(crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn::as_BaseChangedGameFeatureListener_mut(self), p1) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for ChangedGameFeatureListener {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListener::onEvent(crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn::as_BaseChangedGameFeatureListener_mut(self), p1) }
}

impl ChangedGameFeatureListener {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BaseChangedGameFeatureListener::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ChangedGameFeatureListener>>> {
        return ChangedGameFeatureListener_gameFeatureListener.with(Clone::clone).clone();
    }
    

    pub fn isChangedGameConfiguration(&mut self, mut gameConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>>) -> bool {
        return jcall!(self.list).contains(crate::java::lang::JavaSelf::java_box_reference(gameConfiguration.clone()));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::event::GameFeatureListenerInterface::GameFeatureListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::event::GameFeatureListenerInterface::GameFeatureListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ChangedGameFeatureListener BaseChangedGameFeatureListener ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ChangedGameFeatureListener BaseChangedGameFeatureListener ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn>>));
        }
        this
    }
}
impl std::ops::Deref for ChangedGameFeatureListener {
    type Target = BaseChangedGameFeatureListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ChangedGameFeatureListener {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListenerDyn for ChangedGameFeatureListener {
    fn as_BaseChangedGameFeatureListener(&self) -> &crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListener { &self.base }
    fn as_BaseChangedGameFeatureListener_mut(&mut self) -> &mut crate::org::allbinary::game::configuration::event::BaseChangedGameFeatureListener::BaseChangedGameFeatureListener { &mut self.base }
}


