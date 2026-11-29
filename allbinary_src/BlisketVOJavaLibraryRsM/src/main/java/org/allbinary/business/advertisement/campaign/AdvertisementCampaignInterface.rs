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
// package org.allbinary.business.advertisement.campaign
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::advertisement::AdvertisementsInterface::AdvertisementsInterface;
use crate::org::allbinary::business::advertisement::search::AdvertisementSearchInterface::AdvertisementSearchInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait AdvertisementCampaignInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    fn getName(&mut self) -> String;
    

    fn getComponent(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>>;
    

    fn setName(&mut self, name: String);
    

    fn setComponentName(&mut self, name: String);
    

    fn search(&mut self, advertisementSearchInterface: Option<Rc<RefCell<dyn AdvertisementSearchInterface>>>) -> Option<Rc<RefCell<dyn AdvertisementsInterface>>>;
}


