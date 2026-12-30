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
// package org.allbinary.media.graphics.geography.map.racetrack
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RaceTrackGeographicMapCellType {
    pub base: GeographicMapCellType,
    pub name: String,
    pub travelCost: i32,
}


impl RaceTrackGeographicMapCellType {
    

    pub fn new_struct(mut name: String, mut r#type: i32, mut travelCost: i32, mut reset: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, r#type, travelCost, reset);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut r#type: i32, mut travelCost: i32, mut reset: i32) {
        let this: &mut Self = self;
    this.base.init_struct(r#type.clone(), reset.clone());
        // super(...) is in the struct literal above
        this.name = name.clone();
        this.travelCost = travelCost.clone();
    }

    pub fn new(mut name: String, mut r#type: i32, mut travelCost: i32, mut reset: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, r#type, travelCost, reset);
        this
    }
    

    pub fn getTravelCost(&mut self) -> i32 {
        return self.travelCost.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackGeographicMapCellType GeographicMapCellType ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackGeographicMapCellType GeographicMapCellType ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: GeographicMapCellType::default_struct(),
            name: String::new(),
            travelCost: 0,
        }
    }
}
impl std::ops::Deref for RaceTrackGeographicMapCellType {
    type Target = GeographicMapCellType;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RaceTrackGeographicMapCellType {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn for RaceTrackGeographicMapCellType {
    fn as_GeographicMapCellType(&self) -> &crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellType { &self.base }
    fn as_GeographicMapCellType_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellType { &mut self.base }
}


