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
// package org.allbinary.logic.system.security.licensing
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEvent::GameNotificationEvent;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEventHandler::GameNotificationEventHandler;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::media::audio::ErrorSound::ErrorSound;
use crate::org::allbinary::media::audio::PrimaryPlayerQueueFactory::PrimaryPlayerQueueFactory;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LockedFeatureNotificationUtil {
    pub gameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LockedFeatureNotificationUtil
impl crate::java::lang::JavaCycles::JavaTrace for LockedFeatureNotificationUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameNotificationEvent, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameNotificationEvent);
    }
}

pub static LockedFeatureNotificationUtil_instance: crate::JavaStatic<Option<Rc<RefCell<LockedFeatureNotificationUtil>>>> = crate::JavaStatic::new(|| LockedFeatureNotificationUtil::new());

impl LockedFeatureNotificationUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java default constructor on the object (base default constructor and field initializers)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
        this.gameNotificationEvent = GameNotificationEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::logic::system::security::licensing::LockedFeatureNotificationUtil::LockedFeatureNotificationUtil>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(LicenseStrings::LicenseStrings::getInstance()).LOCKED.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(3); java_argument }, { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).RED.clone(); java_field }).clone(); java_argument }, { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument });
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LockedFeatureNotificationUtil>>> {
        return LockedFeatureNotificationUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn fire(&mut self) {
        jcall!(PrimaryPlayerQueueFactory::getInstance()).add({ let java_argument = ErrorSound::getInstance(); java_argument });
        { let java_arguments = (self.gameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
    }
    

    // throws Exception
    pub fn fireWithColor(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        jcall!(PrimaryPlayerQueueFactory::getInstance()).add({ let java_argument = ErrorSound::getInstance(); java_argument });
        jcall!(self.gameNotificationEvent).setBasicColorP(basicColor.clone());
        { let java_arguments = (self.gameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " LockedFeatureNotificationUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            gameNotificationEvent: None,
        }
    }
}

