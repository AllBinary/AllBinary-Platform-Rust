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
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use super::PressGameKeyEventHandler::PressGameKeyEventHandler;
use super::UpGameKeyEventHandler::UpGameKeyEventHandler;
use super::DownGameKeyEventHandler::DownGameKeyEventHandler;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameKeyEventHandler {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub pressGameKeyEventHandler: Option<Rc<RefCell<PressGameKeyEventHandler>>>,
    pub upGameKeyEventHandler: Option<Rc<RefCell<UpGameKeyEventHandler>>>,
    pub downGameKeyEventHandler: Option<Rc<RefCell<DownGameKeyEventHandler>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameKeyEventHandler
impl crate::java::lang::JavaCycles::JavaTrace for GameKeyEventHandler {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.pressGameKeyEventHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.upGameKeyEventHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.downGameKeyEventHandler, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.pressGameKeyEventHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.upGameKeyEventHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.downGameKeyEventHandler);
    }
}

pub static GameKeyEventHandler_instance: crate::JavaStatic<Option<Rc<RefCell<GameKeyEventHandler>>>> = crate::JavaStatic::new(|| GameKeyEventHandler::new());

impl GameKeyEventHandler {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            pressGameKeyEventHandler: None,
            upGameKeyEventHandler: None,
            downGameKeyEventHandler: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.pressGameKeyEventHandler = PressGameKeyEventHandler::getInstance();
        this.upGameKeyEventHandler = UpGameKeyEventHandler::getInstance();
        this.downGameKeyEventHandler = DownGameKeyEventHandler::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GameKeyEventHandler>>> {
        return GameKeyEventHandler_instance.with(Clone::clone).clone();
    }
    

    // synchronized
    pub fn removeAllListeners(&mut self) {
        jcall!(self.pressGameKeyEventHandler).removeAllListeners();
        jcall!(self.upGameKeyEventHandler).removeAllListeners();
        jcall!(self.downGameKeyEventHandler).removeAllListeners();
    }
    

    pub fn addListenerForPlayer(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>, mut playerInputId: i32) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(eventListenerInterface).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).ADD_LISTENER.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        jcall!(self.pressGameKeyEventHandler).addListenerSingleThreaded(eventListenerInterface.clone());
        jcall!(jcall!(self.upGameKeyEventHandler).getInstanceForPlayer(playerInputId.clone())).addListenerSingleThreaded(eventListenerInterface.clone());
        jcall!(jcall!(self.downGameKeyEventHandler).getInstanceForPlayer(playerInputId.clone())).addListenerSingleThreaded(eventListenerInterface.clone());
    }
    

    pub fn addListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(eventListenerInterface).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).ADD_LISTENER.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        jcall!(self.pressGameKeyEventHandler).addListenerSingleThreaded(eventListenerInterface.clone());
        jcall!(self.upGameKeyEventHandler).addListenerSingleThreaded(eventListenerInterface.clone());
        jcall!(self.downGameKeyEventHandler).addListenerSingleThreaded(eventListenerInterface.clone());
    }
    

    pub fn removeListener(&mut self, mut eventListenerInterface: Option<Rc<RefCell<dyn EventListenerInterface>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(eventListenerInterface).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).REMOVE_LISTENER.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        jcall!(self.pressGameKeyEventHandler).removeListenerSingleThreaded(eventListenerInterface.clone());
        jcall!(self.upGameKeyEventHandler).removeListenerSingleThreaded(eventListenerInterface.clone());
        jcall!(self.downGameKeyEventHandler).removeListenerSingleThreaded(eventListenerInterface.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameKeyEventHandler ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            pressGameKeyEventHandler: None,
            upGameKeyEventHandler: None,
            downGameKeyEventHandler: None,
        }
    }
}

