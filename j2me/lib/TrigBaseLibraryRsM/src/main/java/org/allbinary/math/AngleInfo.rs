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
// package org.allbinary.math
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::jsinterop::annotations::JsType;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::jsinterop::annotations::JsMethod;
use crate::jsinterop::annotations::JsConstructor;
use super::AngleIncrementInfo::AngleIncrementInfo;
use super::FrameUtil::FrameUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AngleInfo {
    pub angleIncrementInfo: Option<Rc<RefCell<AngleIncrementInfo>>>,
    pub angle: i16,
    pub frameUtil: Option<Rc<RefCell<FrameUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AngleInfo
impl crate::java::lang::JavaCycles::JavaTrace for AngleInfo {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.angleIncrementInfo, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.frameUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.angleIncrementInfo);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.frameUtil);
    }
}

pub static AngleInfo_ANGLE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Angle: "));

impl AngleInfo {
    

    pub fn getInstance(mut angleIncrement: i16) -> Option<Rc<RefCell<AngleInfo>>> {
        return AngleInfo::new({ let java_argument = jcall!(AngleIncrementInfoFactory::AngleIncrementInfoFactory::getInstance()).getAt(angleIncrement.clone()); java_argument });
    }
    

    pub fn new_struct(mut angleIncrementInfo: Option<Rc<RefCell<AngleIncrementInfo>>>) -> Self {
        let mut this = Self {
            angleIncrementInfo: None,
            angle: 0,
            frameUtil: None,
        };
        this.angle = 0;
        this.frameUtil = FrameUtil::getInstance();
        this.angleIncrementInfo = angleIncrementInfo.clone();
        this
    }

    pub fn new(mut angleIncrementInfo: Option<Rc<RefCell<AngleIncrementInfo>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(angleIncrementInfo))))
    }
    

    pub fn adjustAngle(&mut self, mut frame: i32) {
        let mut newAngle: i32 = ((jcall!(self.angleIncrementInfo).getAngleIncrement()) as i32) * frame - 90;
        { let java_arguments = (((jcall!(self.frameUtil).adjustAngleToFrameAngle(newAngle.clone())) as i16),); self.setAngle(java_arguments.0) };
    }
    

    pub fn getAngle(&mut self) -> i16 {
        return self.angle.clone();
    }
    

    pub fn setAngle(&mut self, mut angle: i16) {
        self.angle = angle.clone();
    }
    

    pub fn getAngleIncrementInfo(&mut self) -> Option<Rc<RefCell<AngleIncrementInfo>>> {
        return self.angleIncrementInfo.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(AngleInfo_ANGLE.with(Clone::clone).clone());
        jcall!(stringBuffer).appendshort(self.angle.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append({ let java_argument = jcall!(StringUtil::getInstance()).toString({ let java_argument = crate::java_into_object(self.getAngleIncrementInfo()); java_argument }); java_argument });
        return jcall!(stringBuffer).toString();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            angleIncrementInfo: None,
            angle: 0,
            frameUtil: None,
        }
    }
}

