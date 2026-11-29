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
use crate::android::app::Activity::Activity;
use crate::android::content::res::Configuration::Configuration;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use super::TouchScreenFactory::TouchScreenFactory;
use super::TouchScreenTypesFactory::TouchScreenTypesFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct TouchScreenTypeFactory {
}

pub static TouchScreenTypeFactory_instance: crate::JavaStatic<Option<Rc<RefCell<TouchScreenTypeFactory>>>> = crate::JavaStatic::new(|| TouchScreenTypeFactory::new());

impl TouchScreenTypeFactory {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<TouchScreenTypeFactory>>> {
        return TouchScreenTypeFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn update(&mut self, mut activity: Option<Rc<RefCell<Activity>>>) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let mut touchScreenFactory: Option<Rc<RefCell<TouchScreenFactory>>> = TouchScreenFactory::getInstance();
        let mut touchScreenTypesFactory: Option<Rc<RefCell<TouchScreenTypesFactory>>> = TouchScreenTypesFactory::getInstance();
        let mut configuration: Option<Rc<RefCell<Configuration>>> = jcall!(jcall!(activity).getResources()).getConfiguration();
        let mut touchScreen: i32 = ({ let java_field = jcall!(configuration).touchscreen.clone(); java_field }).clone();
        if touchScreen == unsafe { crate::android::content::res::Configuration::Configuration_TOUCHSCREEN_FINGER.clone() } {
            jcall!(touchScreenFactory).setTouchScreenType(({ let java_field = jcall!(touchScreenTypesFactory).FINGER.clone(); java_field }).clone());
            if !jcall!(touchScreenFactory).isTouch() {
                PreLogUtil::put(String::from("Not Really Exception: This indicates that a touch screen does exist but is not API8 so we will try it"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).PROCESS.clone(); java_field }).clone());
                jcall!(touchScreenFactory).setTouch(true);
            }
        } else if touchScreen == unsafe { crate::android::content::res::Configuration::Configuration_TOUCHSCREEN_STYLUS.clone() } {
            jcall!(touchScreenFactory).setTouchScreenType(({ let java_field = jcall!(touchScreenTypesFactory).STYLUS.clone(); java_field }).clone());
            if !jcall!(touchScreenFactory).isTouch() {
                PreLogUtil::put(String::from("Not Really Exception: This indicates that a touch screen does exist but is not API8 so we will try it"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).PROCESS.clone(); java_field }).clone());
                jcall!(touchScreenFactory).setTouch(true);
            }
        } else if touchScreen == unsafe { crate::android::content::res::Configuration::Configuration_TOUCHSCREEN_NOTOUCH.clone() } {
            jcall!(touchScreenFactory).setTouchScreenType(({ let java_field = jcall!(touchScreenTypesFactory).NOTOUCH.clone(); java_field }).clone());
        } else if touchScreen == unsafe { crate::android::content::res::Configuration::Configuration_TOUCHSCREEN_UNDEFINED.clone() } {
            jcall!(touchScreenFactory).setTouchScreenType(({ let java_field = jcall!(touchScreenTypesFactory).UNDEFINED.clone(); java_field }).clone());
        }
    }
}

