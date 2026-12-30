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
// package org.allbinary.media.graphics.geography.map
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::java::lang::RuntimeException::*;
use super::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GeographicMapCellType {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub r#type: i32,
}

pub static GeographicMapCellType_NULL_GEOGRAPHIC_MAP_CELL_TYPE_ARRAY: crate::JavaStatic<Vec<Option<Rc<RefCell<dyn GeographicMapCellTypeDyn>>>>> = crate::JavaStatic::new(|| vec![None; (0) as usize]);
pub static GeographicMapCellType_NULL_GEOGRAPHIC_MAP_CELL_TYPE: crate::JavaStatic<Option<Rc<RefCell<dyn GeographicMapCellTypeDyn>>>> = crate::JavaStatic::new(|| GeographicMapCellType::new(i32::MIN.clone(), 0).map(|reference| reference as Rc<RefCell<dyn GeographicMapCellTypeDyn>>));

impl GeographicMapCellType {
    

    pub fn new_struct(mut r#type: i32, mut reset: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(r#type, reset);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut r#type: i32, mut reset: i32) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.r#type = r#type.clone();
        if r#type != i32::MIN {
            let mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>> = GeographicMapCellTypeFactory::getInstance();
            let mut java_null_geographicMapCellTypeArray: Vec<Option<Rc<RefCell<dyn GeographicMapCellTypeDyn>>>> = Vec::new(); let mut geographicMapCellTypeArray: &mut Vec<Option<Rc<RefCell<dyn GeographicMapCellTypeDyn>>>> = match &(geographicMapCellTypeFactory) { Some(java_reference) => unsafe { &mut (*java_reference.as_ptr()).as_GeographicMapCellTypeFactory_mut().geographicMapCellTypeArray }, None => &mut java_null_geographicMapCellTypeArray };
            if crate::java::lang::JavaSelf::java_is_null(&(geographicMapCellTypeArray[(r#type) as usize])) || reset == 1 {
                geographicMapCellTypeArray[(r#type) as usize] = crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>(crate::java::lang::JavaSelf::java_self_address(&*this));
            } else {
                if reset != -1 {
                    panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
                }
            }
        }
    }

    pub fn new(mut r#type: i32, mut reset: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(r#type, reset);
        this
    }
    

    pub fn getType(&mut self) -> i32 {
        return self.r#type.clone();
    }
    

    pub fn toString(&mut self) -> String {
        return ({ let receiver = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(self.r#type.clone()); receiver }).expect("NullPointerException").to_string();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GeographicMapCellType ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            r#type: 0,
        }
    }
}
pub trait GeographicMapCellTypeDyn: std::any::Any {
    fn as_GeographicMapCellType(&self) -> &GeographicMapCellType;
    fn as_GeographicMapCellType_mut(&mut self) -> &mut GeographicMapCellType;
    fn getType(&mut self) -> i32 { GeographicMapCellType::getType(self.as_GeographicMapCellType_mut()) }
    fn toString(&mut self) -> String { GeographicMapCellType::toString(self.as_GeographicMapCellType_mut()) }
}
impl GeographicMapCellTypeDyn for GeographicMapCellType {
    fn as_GeographicMapCellType(&self) -> &GeographicMapCellType { self }
    fn as_GeographicMapCellType_mut(&mut self) -> &mut GeographicMapCellType { self }
}


