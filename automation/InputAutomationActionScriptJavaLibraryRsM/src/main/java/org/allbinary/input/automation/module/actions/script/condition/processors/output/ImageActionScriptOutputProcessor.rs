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
// package org.allbinary.input.automation.module.actions.script.condition.processors.output
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::input::media::image::InputImageIOInterfaceFactory::InputImageIOInterfaceFactory;
use crate::org::allbinary::input::media::image::InputImageType::InputImageType;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::media::image::io::ImageIOInterface::ImageIOInterface;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::ImageTypes::ImageTypes;
use super::ImageActionScriptOutputInterface::ImageActionScriptOutputInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ImageActionScriptOutputProcessor {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}


impl ImageActionScriptOutputProcessor {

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
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn process(mut imageActionScriptOutputInterface: Option<Rc<RefCell<dyn ImageActionScriptOutputInterface>>>, mut frame: Option<i64>) {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(logUtil).putF(format!("{}{}", String::from("Start - Processing at: "), jcall!(imageActionScriptOutputInterface).toString()), crate::java_into_object(String::from("ImageActionScriptOutputProcessor")), ({ let java_field = jcall!(commonStrings).PROCESS.clone(); java_field }).clone());
        let mut imageTypes: Option<Rc<RefCell<ImageTypes>>> = jcall!(imageActionScriptOutputInterface).getImageTypes();
        let mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(imageTypes).getVector();
        let mut size: i32 = jcall!(vector).size();
        for index in (0..size) {
            let mut imageType: Option<Rc<RefCell<InputImageType>>> = { let java_object = (jcall!(vector).get(index.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<InputImageType>>>>().expect("ClassCastException").clone()) };
            let mut imageIOInterface: Option<Rc<RefCell<dyn ImageIOInterface>>> = InputImageIOInterfaceFactory::getInstance(imageType.clone());
            jcall!(imageIOInterface).save(frame.clone());
        }
    }
}

