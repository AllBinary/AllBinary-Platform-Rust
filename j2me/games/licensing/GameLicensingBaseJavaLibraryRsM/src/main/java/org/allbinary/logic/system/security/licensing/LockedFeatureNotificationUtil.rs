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
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct LockedFeatureNotificationUtil {
    pub gameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
}

pub static LockedFeatureNotificationUtil_instance: crate::JavaStatic<Option<Rc<RefCell<LockedFeatureNotificationUtil>>>> = crate::JavaStatic::new(|| LockedFeatureNotificationUtil::new());

impl LockedFeatureNotificationUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            gameNotificationEvent: None,
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        { let this = Some(Rc::new(RefCell::new(Self::new_struct())));
        jcall!(this).gameNotificationEvent = GameNotificationEvent::new((|java_value: Option<Rc<RefCell<_>>>| java_value.map(|reference| Rc::new(RefCell::new(Box::new(Some(reference)) as Box<dyn std::any::Any>))))(this.clone()), ({ let java_field = jcall!(LicenseStrings::LicenseStrings::getInstance()).LOCKED.clone(); java_field }).clone(), jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(3), ({ let java_field = jcall!(BasicColorFactory::getInstance()).RED.clone(); java_field }).clone(), ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone());
        this }
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LockedFeatureNotificationUtil>>> {
        return LockedFeatureNotificationUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn fire(&mut self) {
        jcall!(PrimaryPlayerQueueFactory::getInstance()).add(ErrorSound::getInstance());
        jcall!(GameNotificationEventHandler::getInstance()).fireEvent(self.gameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
    }
    

    // throws Exception
    pub fn fireWithColor(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        jcall!(PrimaryPlayerQueueFactory::getInstance()).add(ErrorSound::getInstance());
        jcall!(self.gameNotificationEvent).setBasicColorP(basicColor.clone());
        jcall!(GameNotificationEventHandler::getInstance()).fireEvent(self.gameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
    }
}

