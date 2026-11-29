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
// package org.allbinary.business.user.modules.configuration
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::time::created::TimeCreated::TimeCreated;
use crate::org::allbinary::business::time::modified::TimeLastModified::TimeLastModified;
use crate::org::allbinary::logic::communication::smtp::configuration::user::UserEmailConfigurationInterface::UserEmailConfigurationInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait UserConfigurationInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    fn getUserEmailConfigurationInterface(&mut self) -> Option<Rc<RefCell<dyn UserEmailConfigurationInterface>>>;
    

    fn setUserEmailConfigurationInterface(&mut self, userEmailConfigurationInterface: Option<Rc<RefCell<dyn UserEmailConfigurationInterface>>>);
    

    fn getTimeCreated(&mut self) -> Option<Rc<RefCell<TimeCreated>>>;
    

    fn getTimeLastModified(&mut self) -> Option<Rc<RefCell<TimeLastModified>>>;
    

    fn setTimeCreated(&mut self, timeCreated: Option<Rc<RefCell<TimeCreated>>>);
    

    fn setTimeLastModified(&mut self, timeLastModified: Option<Rc<RefCell<TimeLastModified>>>);
}


