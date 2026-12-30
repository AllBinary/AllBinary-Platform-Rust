// 
// AllBinary Open License Version 1 
// Copyright (c) 2003 AllBinary 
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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::math::PositionStrings::PositionStrings;
use crate::org::allbinary::util::ABHashtable::ABHashtable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerUtil {
}

pub static LayerUtil_HASHTABLE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Hashtable: "));

impl LayerUtil {

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn toString(mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut x: i32, mut y: i32, mut z: i32) -> String {
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        let mut positionStrings: Option<Rc<RefCell<PositionStrings>>> = PositionStrings::getInstance();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(LayerUtil_HASHTABLE.with(Clone::clone).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(hashtable.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).X_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(x.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Y_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(y.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Z_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(z.clone());
        return jcall!(stringBuffer).toString();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

