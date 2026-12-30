// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.platform.graphics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Image::Image;
use super::PlatformBitmapBase::PlatformBitmapBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PlatformBitmapBaseFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PlatformBitmapBaseFactory
impl crate::java::lang::JavaCycles::JavaTrace for PlatformBitmapBaseFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static PlatformBitmapBaseFactory_NULL_PLATFORM_BITMAP_BASE_FACTORY: crate::JavaStatic<Option<Rc<RefCell<dyn PlatformBitmapBaseFactoryDyn>>>> = crate::JavaStatic::new(|| PlatformBitmapBaseFactory::new().map(|reference| reference as Rc<RefCell<dyn PlatformBitmapBaseFactoryDyn>>));

impl PlatformBitmapBaseFactory {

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
    

    pub fn createBitmap(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn>>> {
        return crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBase_NULL_PLATFORM_BITMAP_BASE.with(Clone::clone).clone();
    }
}
pub trait PlatformBitmapBaseFactoryDyn: std::any::Any {
    fn as_PlatformBitmapBaseFactory(&self) -> &PlatformBitmapBaseFactory;
    fn as_PlatformBitmapBaseFactory_mut(&mut self) -> &mut PlatformBitmapBaseFactory;
    fn createBitmap(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn>>> { PlatformBitmapBaseFactory::createBitmap(self.as_PlatformBitmapBaseFactory_mut(), image) }
}
impl PlatformBitmapBaseFactoryDyn for PlatformBitmapBaseFactory {
    fn as_PlatformBitmapBaseFactory(&self) -> &PlatformBitmapBaseFactory { self }
    fn as_PlatformBitmapBaseFactory_mut(&mut self) -> &mut PlatformBitmapBaseFactory { self }
}


