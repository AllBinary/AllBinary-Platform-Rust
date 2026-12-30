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
use crate::org::allbinary::game::input::CompleteMotionGestureInputEventHandler::CompleteMotionGestureInputEventHandler;
use crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEvent;
use crate::org::allbinary::game::input::motion::action::GameKeyFromMotionGestureEventListener::GameKeyFromMotionGestureEventListener;
use crate::org::allbinary::input::motion::gesture::MotionGestureToMotionGestureActionAssociation::MotionGestureToMotionGestureActionAssociation;
use crate::org::allbinary::input::motion::gesture::configuration::MotionGestureConfiguration::MotionGestureConfiguration;
use crate::org::allbinary::input::motion::gesture::configuration::MotionGestureConfigurationFactory::MotionGestureConfigurationFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::java::lang::Exception::*;
use super::CompleteMotionGestureListenerInterface::CompleteMotionGestureListenerInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ResolveCompleteMotionGestureListener {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ResolveCompleteMotionGestureListener
impl crate::java::lang::JavaCycles::JavaTrace for ResolveCompleteMotionGestureListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

impl CompleteMotionGestureListenerInterface for ResolveCompleteMotionGestureListener {
    fn onMotionGestureCompleted(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { Self::onMotionGestureCompleted(self, list) }
}

impl ResolveCompleteMotionGestureListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(this.logUtil).putF(String::from("MotionGesture to CompleteMotionGesture Reciever"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        jcall!(CompleteMotionGestureInputEventHandler::getInstance()).addListener(GameKeyFromMotionGestureEventListener::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEventListener::CompleteMotionGestureInputEventListenerDyn>>));
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    // throws Exception
    pub fn onMotionGestureCompleted(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut configuration: Option<Rc<RefCell<MotionGestureConfiguration>>> = MotionGestureConfigurationFactory::getInstance();
        let mut commandActionsList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(configuration).getAssociateCommandActionsList();
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(commandActionsList)) };
        for index in (0..=size - 1).rev() {
            let mut association: Option<Rc<RefCell<MotionGestureToMotionGestureActionAssociation>>> = { let java_object = (jcall!(commandActionsList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<MotionGestureToMotionGestureActionAssociation>>>>().expect("ClassCastException").clone() }) };
            if jcall!(association).isMotionGestureArrayEquals(list.clone()) == true {
                let mut completeMotionGestureInputEvent: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>>> = (jcall!(association).getCommandAction()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                { let java_arguments = (completeMotionGestureInputEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(CompleteMotionGestureInputEventHandler::getInstance()), java_arguments.0) };
                break;
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn CompleteMotionGestureListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn CompleteMotionGestureListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ResolveCompleteMotionGestureListener ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
        }
    }
}

