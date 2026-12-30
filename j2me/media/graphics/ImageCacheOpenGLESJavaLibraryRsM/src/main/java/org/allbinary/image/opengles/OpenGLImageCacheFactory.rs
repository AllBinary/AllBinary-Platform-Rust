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
// package org.allbinary.image.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::image::ImageCache::ImageCache;
use super::OpenGLImageCache::OpenGLImageCache;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//ImageCacheOpenGLESJavaLibrary
pub struct OpenGLImageCacheFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLImageCacheFactory
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLImageCacheFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static OpenGLImageCacheFactory_IMAGE_CACHE: crate::JavaStatic<Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>> = crate::JavaStatic::new(|| OpenGLImageCache::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>));

impl OpenGLImageCacheFactory {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>> {
        return OpenGLImageCacheFactory_IMAGE_CACHE.with(Clone::clone).clone();
    }
    

    pub fn init() {
    }
}

