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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEvent::GameNotificationEvent;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEventHandler::GameNotificationEventHandler;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::media::audio::ErrorSound::ErrorSound;
use crate::org::allbinary::media::audio::PrimaryPlayerQueueFactory::PrimaryPlayerQueueFactory;
use crate::org::allbinary::media::audio::SelectSound::SelectSound;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TextNotificationUtil {
    pub TWO: Option<i32>,
    pub FALSE: Option<bool>,
    pub gameNotificationEventHandler: Option<Rc<RefCell<GameNotificationEventHandler>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TextNotificationUtil
impl crate::java::lang::JavaCycles::JavaTrace for TextNotificationUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameNotificationEventHandler, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameNotificationEventHandler);
    }
}

pub static TextNotificationUtil_instance: crate::JavaStatic<Option<Rc<RefCell<TextNotificationUtil>>>> = crate::JavaStatic::new(|| TextNotificationUtil::new());

impl TextNotificationUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            TWO: None,
            FALSE: None,
            gameNotificationEventHandler: None,
        };
        this.TWO = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(2);
        this.FALSE = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone();
        this.gameNotificationEventHandler = GameNotificationEventHandler::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TextNotificationUtil>>> {
        return TextNotificationUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn fireError(&mut self, mut message: String) {
        jcall!(PrimaryPlayerQueueFactory::getInstance()).add(ErrorSound::getInstance());
        self.fire(message.clone());
    }
    

    // throws Exception
    pub fn fireNew(&mut self, mut message: String) {
        jcall!(PrimaryPlayerQueueFactory::getInstance()).add(SelectSound::getInstance());
        self.fire(message.clone());
    }
    

    // throws Exception
    pub fn fireSuccess(&mut self, mut message: String) {
        jcall!(PrimaryPlayerQueueFactory::getInstance()).add(SelectSound::getInstance());
        self.fire(message.clone());
    }
    

    // throws Exception
    pub fn fire(&mut self, mut message: String) {
        let mut gameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>> = GameNotificationEvent::new(None /* Java this: a &mut self method has no Rc of itself */, message.clone(), self.TWO.clone(), ({ let java_field = jcall!(BasicColorFactory::getInstance()).RED.clone(); java_field }).clone(), self.FALSE.clone());
        jcall!(self.gameNotificationEventHandler).fireEvent(gameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
    }
}

