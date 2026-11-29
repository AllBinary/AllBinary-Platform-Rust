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
// package org.allbinary.media.image.comparison.pixel
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::util::cache::AutomaticCacheInterface::AutomaticCacheInterface;
use crate::org::allbinary::logic::util::cache::CacheInterfaceFactory::CacheInterfaceFactory;
use crate::org::allbinary::logic::util::cache::CachePolicyFactory::CachePolicyFactory;
use crate::org::allbinary::logic::util::cache::CacheTypeFactory::CacheTypeFactory;
use crate::org::allbinary::media::image::comparison::color::ColorDelta::ColorDelta;
use crate::org::allbinary::media::image::comparison::color::ColorDeltaFactory::ColorDeltaFactory;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::PixelDelta::PixelDelta;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct PixelDeltaFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}

pub static mut PixelDeltaFactory_cacheInterface: std::cell::LazyCell<Option<Rc<RefCell<dyn AutomaticCacheInterface>>>> = std::cell::LazyCell::new(|| None);

impl PixelDeltaFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    // Java static initializer: call this once at startup
    pub fn static_init() {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let mut STATIC_BLOCK: String = String::from("Static Block");
        let mut instance: String = String::from("PixelDeltaFactory");
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(logUtil).putF(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(instance.clone()), STATIC_BLOCK.clone());
            unsafe { *PixelDeltaFactory_cacheInterface = (|| -> Option<Rc<RefCell<dyn AutomaticCacheInterface>>> { panic!("ClassCastException: a Rust dyn CacheInterface cannot be cast to dyn AutomaticCacheInterface") })() };
            jcall!(logUtil).putF(({ let java_field = jcall!(commonStrings).END.clone(); java_field }).clone(), crate::java_into_object(instance.clone()), STATIC_BLOCK.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(instance.clone()), STATIC_BLOCK.clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn getInstance(mut x: i32, mut y: i32, mut rgb1: i32, mut rgb2: i32) -> Option<Rc<RefCell<PixelDelta>>> {
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(PointFactory::getInstance()).createXY(x.clone(), y.clone());
        let mut colorDelta: Option<Rc<RefCell<ColorDelta>>> = ColorDeltaFactory::getInstance(rgb1.clone(), rgb2.clone());
        let mut pixelDelta: Option<Rc<RefCell<PixelDelta>>> = (jcall!(unsafe { PixelDeltaFactory_cacheInterface.clone() }).get(crate::java_into_object(PixelDelta::getKey2(point.clone(), colorDelta.clone())))).clone().map(|reference| { assert!({ let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<PixelDelta>() }, "ClassCastException: not a PixelDelta"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<PixelDelta>) } });
        if pixelDelta.is_none() {
            pixelDelta = PixelDelta::new(point.clone(), colorDelta.clone());
        }
        return pixelDelta.clone();
    }

    // Java class initialization: the static initializers, once
    pub fn java_class_init() {
        thread_local! { static JAVA_CLASS_INITIALIZED: std::cell::Cell<bool> = std::cell::Cell::new(false); }
        if JAVA_CLASS_INITIALIZED.with(|initialized| initialized.replace(true)) { return; }
        Self::static_init();
    }
}

