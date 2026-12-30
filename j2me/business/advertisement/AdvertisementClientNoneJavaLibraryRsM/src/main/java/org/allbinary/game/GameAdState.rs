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
// package org.allbinary.game
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBase;
use crate::org::allbinary::business::advertisement::AdConfiguration::AdConfiguration;
use crate::org::allbinary::input::event::VirtualKeyboardEvent::VirtualKeyboardEvent;
use crate::org::allbinary::input::event::VirtualKeyboardEventHandler::VirtualKeyboardEventHandler;
use crate::org::allbinary::input::event::VirtualKeyboardEventListenerInterface::VirtualKeyboardEventListenerInterface;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameAdState {
    pub base: GameAdStateBase,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameAdState
impl crate::java::lang::JavaCycles::JavaTrace for GameAdState {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl VirtualKeyboardEventListenerInterface for GameAdState {
    fn onVirtualKeyboardEvent(&mut self, mut virtualKeyboardEvent: Option<Rc<RefCell<VirtualKeyboardEvent>>>) { Self::onVirtualKeyboardEvent(self, virtualKeyboardEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for GameAdState {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl GameAdState {
    

    pub fn new_struct(mut adConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdConfiguration::AdConfigurationDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(adConfiguration);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut adConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdConfiguration::AdConfigurationDyn>>>) {
        let this: &mut Self = self;
    this.base = GameAdStateBase::new_struct(adConfiguration.clone());
        // super(...) is in the struct literal above
        { let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::addListenerInterface(jcall!(VirtualKeyboardEventHandler::getInstance()), java_arguments.0) };
    }

    pub fn new(mut adConfiguration: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdConfiguration::AdConfigurationDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(adConfiguration);
        this
    }
    

    // throws Exception
    pub fn onVirtualKeyboardEvent(&mut self, mut virtualKeyboardEvent: Option<Rc<RefCell<VirtualKeyboardEvent>>>) {
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        { let java_arguments = (eventObject.clone(),); self.base.onEvent(java_arguments.0) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn VirtualKeyboardEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn VirtualKeyboardEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::event::VirtualKeyboardEventListenerInterface::VirtualKeyboardEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameAdState GameAdStateBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GameAdState GameAdStateBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBaseDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: GameAdStateBase::default_struct(),
        }
    }
}
impl std::ops::Deref for GameAdState {
    type Target = GameAdStateBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameAdState {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBaseDyn for GameAdState {
    fn as_GameAdStateBase(&self) -> &crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBase { &self.base }
    fn as_GameAdStateBase_mut(&mut self) -> &mut crate::org::allbinary::business::advertisement::GameAdStateBase::GameAdStateBase { &mut self.base }
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}


