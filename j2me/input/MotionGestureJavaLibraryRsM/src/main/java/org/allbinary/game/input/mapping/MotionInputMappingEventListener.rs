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
// package org.allbinary.game.input.mapping
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::mapping::event::InputMappingEvent::InputMappingEvent;
use crate::org::allbinary::game::input::mapping::event::InputMappingEventListenerInterface::InputMappingEventListenerInterface;
use crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEventFactory::GameKeyCompleteMotionGestureInputEventFactory;
use crate::org::allbinary::input::motion::button::BasicTouchInputFactory::BasicTouchInputFactory;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct MotionInputMappingEventListener {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MotionInputMappingEventListener
impl crate::java::lang::JavaCycles::JavaTrace for MotionInputMappingEventListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

impl InputMappingEventListenerInterface for MotionInputMappingEventListener {
    fn onInputMappingEvent(&mut self, mut inputMappingEvent: Option<Rc<RefCell<InputMappingEvent>>>) { Self::onInputMappingEvent(self, inputMappingEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for MotionInputMappingEventListener {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl MotionInputMappingEventListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    // throws Exception
    pub fn onInputMappingEvent(&mut self, mut inputMappingEvent: Option<Rc<RefCell<InputMappingEvent>>>) {
        jcall!(GameKeyCompleteMotionGestureInputEventFactory::getInstance()).updateAll();
        jcall!(BasicTouchInputFactory::getInstance()).updateAll(jcall!(inputMappingEvent).getInputToGameKeyMapping());
    }
}

