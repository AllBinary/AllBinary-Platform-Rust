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
// package org.allbinary.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ImageTypeUtil {
    pub PNG: String,
    pub JPG: String,
    pub GIF: String,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}

pub static mut ImageTypeUtil_SINGLETON: std::cell::LazyCell<Option<Rc<RefCell<ImageTypeUtil>>>> = std::cell::LazyCell::new(|| ImageTypeUtil::new());

impl ImageTypeUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            PNG: String::new(),
            JPG: String::new(),
            GIF: String::new(),
            list: None,
        };
        this.PNG = String::from("png");
        this.JPG = String::from("jpg");
        this.GIF = String::from("gif");
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        jcall!(this.list).add(crate::java_into_object(this.JPG.clone()));
        jcall!(this.list).add(crate::java_into_object(this.GIF.clone()));
        jcall!(this.list).add(crate::java_into_object(this.PNG.clone()));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn isSupported(&mut self, mut mediaFileType: String) -> bool {
        mediaFileType = { let java_value = (mediaFileType.to_lowercase()).clone(); java_value };
        for index in (0..={ let java_bound = jcall!(self.list).size() - 1; java_bound }).rev() {
            let mut name: String = { let java_object = (jcall!(self.list).get(index.clone())).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
            if (mediaFileType.cmp(&name.clone()) as i32) == 0 {
                return true;
            }
        }
        return false;
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ImageTypeUtil>>> {
        return unsafe { ImageTypeUtil_SINGLETON.clone() }.clone();
    }
}

