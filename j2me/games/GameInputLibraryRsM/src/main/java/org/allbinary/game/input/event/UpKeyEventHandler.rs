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
// package org.allbinary.game.input.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::LocalPlayerInputIdFactory::LocalPlayerInputIdFactory;
use crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface;
use super::UpKeyEventHandlerBase::UpKeyEventHandlerBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct UpKeyEventHandler {
    pub base: UpKeyEventHandlerBase,
    pub playerInputIdFactory: Option<Rc<RefCell<LocalPlayerInputIdFactory>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of UpKeyEventHandler
impl crate::java::lang::JavaCycles::JavaTrace for UpKeyEventHandler {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.playerInputIdFactory, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.playerInputIdFactory);
    }
}

pub static UpKeyEventHandler_instance: crate::JavaStatic<Option<Rc<RefCell<UpKeyEventHandler>>>> = crate::JavaStatic::new(|| UpKeyEventHandler::new());
pub static UpKeyEventHandler_instanceArray: crate::JavaStatic<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>>>> = crate::JavaStatic::new(|| vec![UpKeyEventHandlerBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>), UpKeyEventHandlerBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>), UpKeyEventHandlerBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>), UpKeyEventHandlerBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>), UpKeyEventHandlerBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>), UpKeyEventHandlerBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>)]);

impl UpKeyEventHandler {
    

    pub fn getInstance() -> Option<Rc<RefCell<UpKeyEventHandler>>> {
        return UpKeyEventHandler_instance.with(Clone::clone).clone();
    }
    

    pub fn getInstanceForDevice(&mut self, mut deviceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>> {
        let mut playerInputId: i32 = jcall!(self.playerInputIdFactory).getPlayerForDevice(deviceId.clone());
        return UpKeyEventHandler_instanceArray.with(Clone::clone)[(playerInputId) as usize].clone();
    }
    

    pub fn getInstanceForPlayer(&mut self, mut playerInputId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn>>> {
        return UpKeyEventHandler_instanceArray.with(Clone::clone)[(playerInputId) as usize].clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: UpKeyEventHandlerBase::new_struct(),
            playerInputIdFactory: None,
        };
        this.playerInputIdFactory = LocalPlayerInputIdFactory::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn removeAllListeners(&mut self) {
        self.base.removeAllListeners();
        for index in (0..=(UpKeyEventHandler_instanceArray.with(Clone::clone).len() as i32) - 1).rev() {
            jcall!(UpKeyEventHandler_instanceArray.with(Clone::clone)[(index) as usize]).as_UpKeyEventHandlerBase_mut().removeAllListeners();
        }
    }
    

    pub fn removeListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        { let java_arguments = (eventListenerInterface.clone(),); self.base.removeListenerSingleThreaded(java_arguments.0) };
        for index in (0..=(UpKeyEventHandler_instanceArray.with(Clone::clone).len() as i32) - 1).rev() {
            jcall!(UpKeyEventHandler_instanceArray.with(Clone::clone)[(index) as usize]).removeListenerSingleThreaded(eventListenerInterface.clone());
        }
    }
    

    pub fn removeListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        { let java_arguments = (eventListenerInterface.clone(),); self.base.removeListener(java_arguments.0) };
        for index in (0..=(UpKeyEventHandler_instanceArray.with(Clone::clone).len() as i32) - 1).rev() {
            jcall!(UpKeyEventHandler_instanceArray.with(Clone::clone)[(index) as usize]).as_UpKeyEventHandlerBase_mut().removeListener(eventListenerInterface.clone());
        }
    }
}
impl std::ops::Deref for UpKeyEventHandler {
    type Target = UpKeyEventHandlerBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for UpKeyEventHandler {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBaseDyn for UpKeyEventHandler {
    fn as_UpKeyEventHandlerBase(&self) -> &crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBase { &self.base }
    fn as_UpKeyEventHandlerBase_mut(&mut self) -> &mut crate::org::allbinary::game::input::event::UpKeyEventHandlerBase::UpKeyEventHandlerBase { &mut self.base }
}
impl crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn for UpKeyEventHandler {
    fn as_BasicEventHandler(&self) -> &crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandler { &self.base.base }
    fn as_BasicEventHandler_mut(&mut self) -> &mut crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandler { &mut self.base.base }
    fn removeListenerSingleThreaded(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) { Self::removeListenerSingleThreaded(self, eventListenerInterface) }
}
impl crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface for UpKeyEventHandler {
    fn addListenerInterface(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>>) { crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandler::addListenerInterface(crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn::as_BasicEventHandler_mut(self), p1) }
    fn addListeners(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandler::addListeners(crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn::as_BasicEventHandler_mut(self), p1) }
    fn fireEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandler::fireEvent(crate::org::allbinary::logic::util::event::handler::BasicEventHandler::BasicEventHandlerDyn::as_BasicEventHandler_mut(self), p1) }
    fn removeAllListeners(&mut self) { Self::removeAllListeners(self) }
    fn removeListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) { Self::removeListener(self, eventListenerInterface) }
}


