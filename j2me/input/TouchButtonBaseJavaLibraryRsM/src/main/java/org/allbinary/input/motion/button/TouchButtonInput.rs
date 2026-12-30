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
// package org.allbinary.input.motion.button
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::GameKey::GameKey;
use crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface;
use crate::org::allbinary::game::input::Input::Input;
use crate::org::allbinary::game::input::InputFactory::InputFactory;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::input::event::GameKeyEventFactory::GameKeyEventFactory;
use crate::org::allbinary::game::input::mapping::InputToGameKeyMapping::InputToGameKeyMapping;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchButtonInput {
    pub base: Input,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub gameKeyEventFactory: Option<Rc<RefCell<GameKeyEventFactory>>>,
    pub TOUCH_BUTTON_SOURCE_ID: i32,
    pub gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchButtonInput
impl crate::java::lang::JavaCycles::JavaTrace for TouchButtonInput {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEventFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEvent, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEventFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEvent);
    }
}

impl GameKeyEventSourceInterface for TouchButtonInput {
    fn getSourceId(&mut self) -> i32 { Self::getSourceId(self) }
}

impl TouchButtonInput {
    

    pub fn new_struct(mut id: i32, mut name: String) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(id, name);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut id: i32, mut name: String) {
        let this: &mut Self = self;
    this.base = Input::new_struct(id.clone(), name.clone());
        this.logUtil = LogUtil::getInstance();
        this.gameKeyEventFactory = GameKeyEventFactory::getInstance();
        this.TOUCH_BUTTON_SOURCE_ID = ({ let java_field = jcall!(this.gameKeyEventFactory).TOUCH_BUTTON_SOURCE_ID.clone(); java_field }).clone();
        this.gameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        // super(...) is in the struct literal above
        let mut inputFactory: Option<Rc<RefCell<InputFactory>>> = InputFactory::getInstance();
        jcall!(inputFactory).add({ let java_argument = this.getId(); java_argument }, crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
    }

    pub fn new(mut id: i32, mut name: String) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(id, name);
        this
    }
    

    pub fn update(&mut self, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut gameKey: Option<Rc<RefCell<GameKey>>> = jcall!(inputToGameKeyMapping).getInstance({ let java_argument = self.getId(); java_argument });
            self.gameKeyEvent = { let java_value = ({ let source_id = self.getSourceId(); jcall!(self.gameKeyEventFactory).getInstanceForInputWithSourceId(source_id, gameKey.clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>)) }).clone(); java_value };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).UPDATE.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getSourceId(&mut self) -> i32 {
        return self.TOUCH_BUTTON_SOURCE_ID.clone();
    }
    

    pub fn getGameKeyEvent(&mut self) -> Option<Rc<RefCell<GameKeyEvent>>> {
        return self.gameKeyEvent.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TouchButtonInput Input ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TouchButtonInput Input ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Input::default_struct(),
            logUtil: None,
            gameKeyEventFactory: None,
            TOUCH_BUTTON_SOURCE_ID: 0,
            gameKeyEvent: None,
        }
    }
}
impl std::ops::Deref for TouchButtonInput {
    type Target = Input;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TouchButtonInput {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::Input::InputDyn for TouchButtonInput {
    fn as_Input(&self) -> &crate::org::allbinary::game::input::Input::Input { &self.base }
    fn as_Input_mut(&mut self) -> &mut crate::org::allbinary::game::input::Input::Input { &mut self.base }
}


