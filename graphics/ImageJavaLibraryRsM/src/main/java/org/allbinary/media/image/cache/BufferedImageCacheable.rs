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
// package org.allbinary.media.image.cache
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::image::BufferedImage::BufferedImage;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::util::cache::CacheableInterface::CacheableInterface;
use super::BufferedImageInfo::BufferedImageInfo;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BufferedImageCacheable {
    pub key: Option<Rc<RefCell<BufferedImageInfo>>>,
    pub bufferedImage: Option<Rc<RefCell<BufferedImage>>>,
}

impl CacheableInterface for BufferedImageCacheable {
    fn getKey(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { Self::getKey(self) }
}

impl BufferedImageCacheable {
    

    pub fn new_struct(mut key: Option<Rc<RefCell<BufferedImageInfo>>>) -> Self {
        let mut this = Self {
            key: None,
            bufferedImage: None,
        };
        this.key = key.clone();
        { let java_arguments = (BufferedImage::new(jcall!(key).getWidth(), jcall!(key).getHeight(), jcall!(key).getType()),); this.setBufferedImage(java_arguments.0) };
        this
    }

    pub fn new(mut key: Option<Rc<RefCell<BufferedImageInfo>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(key))))
    }
    

    pub fn getKey(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        return (|java_value: Option<Rc<RefCell<_>>>| java_value.map(|reference| Rc::new(RefCell::new(Box::new(Some(reference)) as Box<dyn std::any::Any>))))(self.key.clone());
    }
    

    pub fn getBufferedImage(&mut self) -> Option<Rc<RefCell<BufferedImage>>> {
        return self.bufferedImage.clone();
    }
    

    pub fn setBufferedImage(&mut self, mut bufferedImage: Option<Rc<RefCell<BufferedImage>>>) {
        self.bufferedImage = bufferedImage.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append({ let java_argument = { let java_type: &str = &std::any::type_name::<Self>(); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }; java_argument });
        jcall!(stringBuffer).append(String::from(" "));
        jcall!(stringBuffer).append({ let java_argument = { let java_object = (self.getKey()).clone(); let value = jcall!(java_object); let value = value.as_ref(); if let Some(text) = value.downcast_ref::<String>() { text.clone() } else if let Some(number) = value.downcast_ref::<i32>() { number.to_string() } else if let Some(number) = value.downcast_ref::<i64>() { number.to_string() } else if let Some(number) = value.downcast_ref::<f64>() { number.to_string() } else if let Some(number) = value.downcast_ref::<f32>() { number.to_string() } else { format!("{:?}", value.type_id()) } }; java_argument });
        return jcall!(stringBuffer).toString();
    }
}

