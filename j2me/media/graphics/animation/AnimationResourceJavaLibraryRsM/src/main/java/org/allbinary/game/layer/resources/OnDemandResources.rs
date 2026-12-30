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
// package org.allbinary.game.layer.resources
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactory;
use crate::org::allbinary::image::ImageCache::ImageCache;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OnDemandResources {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OnDemandResources
impl crate::java::lang::JavaCycles::JavaTrace for OnDemandResources {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static OnDemandResources_NULL_ON_DEMAND_RESOURCES: crate::JavaStatic<Option<Rc<RefCell<dyn OnDemandResourcesDyn>>>> = crate::JavaStatic::new(|| OnDemandResources::new().map(|reference| reference as Rc<RefCell<dyn OnDemandResourcesDyn>>));

impl OnDemandResources {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn waitFor(&mut self) {
    }
    

    // throws Exception
    pub fn init(&mut self) {
    }
    

    // throws Exception
    pub fn initAt(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut resourceAnimationInterfaceFactoryInterfaceFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>>>, mut portion: i32, mut loadingString: String, mut index: i32) -> i32 {
        return 0;
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
        }
    }
}
pub trait OnDemandResourcesDyn: std::any::Any {
    fn as_OnDemandResources(&self) -> &OnDemandResources;
    fn as_OnDemandResources_mut(&mut self) -> &mut OnDemandResources;
    fn waitFor(&mut self) { OnDemandResources::waitFor(self.as_OnDemandResources_mut()) }
    fn init(&mut self) { OnDemandResources::init(self.as_OnDemandResources_mut()) }
    fn initAt(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut resourceAnimationInterfaceFactoryInterfaceFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>>>, mut portion: i32, mut loadingString: String, mut index: i32) -> i32 { OnDemandResources::initAt(self.as_OnDemandResources_mut(), imageCache, resourceAnimationInterfaceFactoryInterfaceFactory, portion, loadingString, index) }
}
impl OnDemandResourcesDyn for OnDemandResources {
    fn as_OnDemandResources(&self) -> &OnDemandResources { self }
    fn as_OnDemandResources_mut(&mut self) -> &mut OnDemandResources { self }
}


