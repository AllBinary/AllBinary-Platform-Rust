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
// package org.allbinary.game.init
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::game::configuration::event::GameInitializedEvent::GameInitializedEvent;
use crate::org::allbinary::game::configuration::event::GameInitializedEventHandler::GameInitializedEventHandler;
use crate::org::allbinary::game::configuration::event::GameInitializedListenerInterface::GameInitializedListenerInterface;
use crate::org::allbinary::game::resource::FeatureResourceInitializationUtil::FeatureResourceInitializationUtil;
use crate::org::allbinary::graphics::threed::SWTJOGLProcessor::SWTJOGLProcessor;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DefaultGameInitializationListener {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub swtJOGLProcessor: Option<Rc<RefCell<SWTJOGLProcessor>>>,
    pub firstTime: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DefaultGameInitializationListener
impl crate::java::lang::JavaCycles::JavaTrace for DefaultGameInitializationListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.swtJOGLProcessor, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.swtJOGLProcessor);
    }
}

impl GameInitializedListenerInterface for DefaultGameInitializationListener {
    fn onGameInitialized(&mut self, mut gameInitializedEvent: Option<Rc<RefCell<GameInitializedEvent>>>) { Self::onGameInitialized(self, gameInitializedEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for DefaultGameInitializationListener {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl DefaultGameInitializationListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            swtJOGLProcessor: None,
            firstTime: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.swtJOGLProcessor = SWTJOGLProcessor::getInstance();
        this.firstTime = true;
        let mut gameInitializedEventHandler: Option<Rc<RefCell<GameInitializedEventHandler>>> = GameInitializedEventHandler::getInstance();
        jcall!(gameInitializedEventHandler).removeAllListeners();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))));
            let mut gameInitializedEventHandler: Option<Rc<RefCell<GameInitializedEventHandler>>> = GameInitializedEventHandler::getInstance();
            jcall!(gameInitializedEventHandler).addListenerInterface(this.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
        this
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onGameInitialized(&mut self, mut gameInitializedEvent: Option<Rc<RefCell<GameInitializedEvent>>>) {
        let mut ON_GAME_INITIALIZED: String = String::from("onGameInitialized");
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ON_GAME_INITIALIZED.clone());
            while !jcall!(self.swtJOGLProcessor).isHolderCreated() {
                jcall!(self.logUtil).putF(({ let java_field = jcall!(commonStrings).UPDATE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ON_GAME_INITIALIZED.clone());
                crate::java::lang::Thread::Thread::sleep((20) as i64);
            }
            jcall!(FeatureResourceInitializationUtil::getInstance()).init({ let java_argument = jcall!(gameInitializedEvent).getLevel(); java_argument });
            if self.firstTime {
                self.firstTime = false;
            } else {
                jcall!(self.swtJOGLProcessor).onSurfaceChanged();
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ON_GAME_INITIALIZED.clone(), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameInitializedListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameInitializedListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::event::GameInitializedListenerInterface::GameInitializedListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " DefaultGameInitializationListener ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            swtJOGLProcessor: None,
            firstTime: false,
        }
    }
}

