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
// package org.allbinary.logic.visual.transform.info
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct TransformInfosData {
    pub NAME: String,
    pub GROUP: String,
    pub ALL: String,
    pub PREVIEW: String,
    pub SMALL_PREVIEW: String,
}

pub static TransformInfosData_instance: crate::JavaStatic<Option<Rc<RefCell<TransformInfosData>>>> = crate::JavaStatic::new(|| TransformInfosData::new());

impl TransformInfosData {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NAME: String::new(),
            GROUP: String::new(),
            ALL: String::new(),
            PREVIEW: String::new(),
            SMALL_PREVIEW: String::new(),
        };
        this.NAME = String::from("TRANSFORM_INFOS_NAME");
        this.GROUP = String::from("TRANSFORM_INFOS_GROUP");
        this.ALL = String::from("TRANSFORM_INFOS_ALL");
        this.PREVIEW = String::from("TRANSFORM_INFOS_PREVIEW");
        this.SMALL_PREVIEW = String::from("TRANSFORM_INFOS_SMALL_PREVIEW");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TransformInfosData>>> {
        return TransformInfosData_instance.with(Clone::clone).clone();
    }
}

