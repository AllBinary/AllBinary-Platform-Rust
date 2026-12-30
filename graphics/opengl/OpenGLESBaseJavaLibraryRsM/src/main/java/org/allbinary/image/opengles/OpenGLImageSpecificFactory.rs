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
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use super::OpenGLImageFactory::OpenGLImageFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OpenGLImageSpecificFactory {
    pub imageFactory: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLImageFactory::OpenGLImageFactoryDyn>>>,
    pub updating: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLImageSpecificFactory
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLImageSpecificFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageFactory);
    }
}

pub static OpenGLImageSpecificFactory_instance: crate::JavaStatic<Option<Rc<RefCell<OpenGLImageSpecificFactory>>>> = crate::JavaStatic::new(|| OpenGLImageSpecificFactory::new());

impl OpenGLImageSpecificFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            imageFactory: None,
            updating: false,
        };
        this.imageFactory = unsafe { crate::org::allbinary::image::opengles::OpenGLImageFactory::OpenGLImageFactory_NULL_OPENGL_IMAGE_FACTORY.clone() }.clone();
        this.updating = false;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<OpenGLImageSpecificFactory>>> {
        return OpenGLImageSpecificFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn setImageFactory(&mut self, mut imageFactory: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLImageFactory::OpenGLImageFactoryDyn>>>) {
        self.imageFactory = imageFactory.clone();
        PreLogUtil::put(jcall!(StringMaker::new()).append(String::from("Selected Image Factory: ")).append(jcall!(StringUtil::getInstance()).toString(crate::java_into_object(self.imageFactory.clone()))).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setImageFactory"));
    }
    

    pub fn getImageFactory(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLImageFactory::OpenGLImageFactoryDyn>>> {
        return self.imageFactory.clone();
    }
}

