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
// package org.allbinary.game.input.motion.action
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEvent;
use crate::org::allbinary::game::input::GameKey::GameKey;
use crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::input::event::GameKeyEventFactory::GameKeyEventFactory;
use crate::org::allbinary::game::input::mapping::InputToGameKeyMapping::InputToGameKeyMapping;
use crate::org::allbinary::input::motion::gesture::MotionGestureInput::MotionGestureInput;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameKeyCompleteMotionGestureInputEvent {
    pub base: CompleteMotionGestureInputEvent,
    pub gameKeyEventFactory: Option<Rc<RefCell<GameKeyEventFactory>>>,
    pub SOURCE_ID: i32,
    pub gameKey: Option<Rc<RefCell<GameKey>>>,
    pub gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>,
    pub inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameKeyCompleteMotionGestureInputEvent
impl crate::java::lang::JavaCycles::JavaTrace for GameKeyCompleteMotionGestureInputEvent {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEventFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKey, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputToGameKeyMapping, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEventFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKey);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputToGameKeyMapping);
    }
}

impl GameKeyEventSourceInterface for GameKeyCompleteMotionGestureInputEvent {
    fn getSourceId(&mut self) -> i32 { Self::getSourceId(self) }
}
impl crate::org::allbinary::game::input::CompleteMotionGestureInputInterface::CompleteMotionGestureInputInterface for GameKeyCompleteMotionGestureInputEvent {
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for GameKeyCompleteMotionGestureInputEvent {
    fn getName(&mut self) -> String { crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEvent::getName(crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn::as_CompleteMotionGestureInputEvent_mut(self)) }
}

impl GameKeyCompleteMotionGestureInputEvent {
    

    pub fn new_struct(mut name: String, mut motionGestureInput: Option<Rc<RefCell<MotionGestureInput>>>, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, motionGestureInput, inputToGameKeyMapping);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut motionGestureInput: Option<Rc<RefCell<MotionGestureInput>>>, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) {
        let this: &mut Self = self;
    this.base.init_struct(name.clone(), motionGestureInput.clone());
        this.gameKeyEventFactory = GameKeyEventFactory::getInstance();
        this.SOURCE_ID = ({ let java_field = jcall!(this.gameKeyEventFactory).MOTION_GESTURE_SOURCE_ID.clone(); java_field }).clone();
        this.gameKey = crate::org::allbinary::game::input::GameKey::GameKey_NULL_GAME_KEY.with(Clone::clone).clone();
        this.gameKeyEvent = crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone();
        // super(...) is in the struct literal above
        this.inputToGameKeyMapping = inputToGameKeyMapping.clone();
        jcall!(GameKeyCompleteMotionGestureInputEventFactory::GameKeyCompleteMotionGestureInputEventFactory::getInstance()).add(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
        { let java_arguments = (); crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn::update(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
    }

    pub fn new(mut name: String, mut motionGestureInput: Option<Rc<RefCell<MotionGestureInput>>>, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, motionGestureInput, inputToGameKeyMapping);
        this
    }
    

    pub fn getSourceId(&mut self) -> i32 {
        return self.SOURCE_ID.clone();
    }
    

    pub fn update(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = ({ let java_argument = { let java_receiver = self.inputToGameKeyMapping.clone(); let java_arguments = ({ let java_argument = jcall!({ let java_arguments = (); crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn::getMotionGestureInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getId(); java_argument },); let java_result = jcall!(java_receiver).getInstance(java_arguments.0); java_result }; java_argument },); crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn::setGameKey(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_arguments = ({ let java_argument = { let java_receiver = self.gameKeyEventFactory.clone(); let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn::getGameKey(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>); java_argument },); let java_result = jcall!(java_receiver).getInstanceForInput(java_arguments.0, java_arguments.1); java_result }; java_argument },); crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn::setGameKeyEvent(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).UPDATE.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn setGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
        self.gameKeyEvent = gameKeyEvent.clone();
    }
    

    pub fn getGameKeyEvent(&mut self) -> Option<Rc<RefCell<GameKeyEvent>>> {
        return self.gameKeyEvent.clone();
    }
    

    pub fn setGameKey(&mut self, mut gameKey: Option<Rc<RefCell<GameKey>>>) {
        self.gameKey = gameKey.clone();
    }
    

    pub fn getGameKey(&mut self) -> Option<Rc<RefCell<GameKey>>> {
        return self.gameKey.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputInterface::CompleteMotionGestureInputInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputInterface::CompleteMotionGestureInputInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameKeyCompleteMotionGestureInputEvent CompleteMotionGestureInputEvent AllBinaryEventObject ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::motion::action::GameKeyCompleteMotionGestureInputEvent::GameKeyCompleteMotionGestureInputEventDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GameKeyCompleteMotionGestureInputEvent CompleteMotionGestureInputEvent AllBinaryEventObject ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " GameKeyCompleteMotionGestureInputEvent CompleteMotionGestureInputEvent AllBinaryEventObject ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CompleteMotionGestureInputEvent::default_struct(),
            gameKeyEventFactory: None,
            SOURCE_ID: 0,
            gameKey: None,
            gameKeyEvent: None,
            inputToGameKeyMapping: None,
        }
    }
}
impl std::ops::Deref for GameKeyCompleteMotionGestureInputEvent {
    type Target = CompleteMotionGestureInputEvent;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameKeyCompleteMotionGestureInputEvent {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait GameKeyCompleteMotionGestureInputEventDyn: crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn + crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface {
    fn as_GameKeyCompleteMotionGestureInputEvent(&self) -> &GameKeyCompleteMotionGestureInputEvent;
    fn as_GameKeyCompleteMotionGestureInputEvent_mut(&mut self) -> &mut GameKeyCompleteMotionGestureInputEvent;
    fn update(&mut self) { GameKeyCompleteMotionGestureInputEvent::update(self.as_GameKeyCompleteMotionGestureInputEvent_mut()) }
    fn setGameKeyEvent(&mut self, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { GameKeyCompleteMotionGestureInputEvent::setGameKeyEvent(self.as_GameKeyCompleteMotionGestureInputEvent_mut(), gameKeyEvent) }
    fn getGameKeyEvent(&mut self) -> Option<Rc<RefCell<GameKeyEvent>>> { GameKeyCompleteMotionGestureInputEvent::getGameKeyEvent(self.as_GameKeyCompleteMotionGestureInputEvent_mut()) }
    fn setGameKey(&mut self, mut gameKey: Option<Rc<RefCell<GameKey>>>) { GameKeyCompleteMotionGestureInputEvent::setGameKey(self.as_GameKeyCompleteMotionGestureInputEvent_mut(), gameKey) }
    fn getGameKey(&mut self) -> Option<Rc<RefCell<GameKey>>> { GameKeyCompleteMotionGestureInputEvent::getGameKey(self.as_GameKeyCompleteMotionGestureInputEvent_mut()) }
}
impl GameKeyCompleteMotionGestureInputEventDyn for GameKeyCompleteMotionGestureInputEvent {
    fn as_GameKeyCompleteMotionGestureInputEvent(&self) -> &GameKeyCompleteMotionGestureInputEvent { self }
    fn as_GameKeyCompleteMotionGestureInputEvent_mut(&mut self) -> &mut GameKeyCompleteMotionGestureInputEvent { self }
}

impl crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEventDyn for GameKeyCompleteMotionGestureInputEvent {
    fn as_CompleteMotionGestureInputEvent(&self) -> &crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEvent { &self.base }
    fn as_CompleteMotionGestureInputEvent_mut(&mut self) -> &mut crate::org::allbinary::game::input::CompleteMotionGestureInputEvent::CompleteMotionGestureInputEvent { &mut self.base }
}
impl crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn for GameKeyCompleteMotionGestureInputEvent {
    fn as_AllBinaryEventObject(&self) -> &crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &self.base.base }
    fn as_AllBinaryEventObject_mut(&mut self) -> &mut crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &mut self.base.base }
}


