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
// package org.allbinary.graphics.pipeline
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::math::Angle::Angle;
use crate::org::allbinary::math::NoDecimalTrigTable::NoDecimalTrigTable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicGraphicsPipeline {
    pub pointBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub noDecimalTrigTable: Option<Rc<RefCell<NoDecimalTrigTable>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicGraphicsPipeline
impl crate::java::lang::JavaCycles::JavaTrace for BasicGraphicsPipeline {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.pointBasicArrayList, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.noDecimalTrigTable, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.pointBasicArrayList);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.noDecimalTrigTable);
    }
}


impl BasicGraphicsPipeline {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut points: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Self {
        let mut this = Self {
            pointBasicArrayList: None,
            noDecimalTrigTable: None,
        };
        this.noDecimalTrigTable = NoDecimalTrigTable::getInstance();
        this.pointBasicArrayList = points.clone();
        this
    }

    pub fn new(mut points: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(points))))
    }
    

    pub fn setInitMatrix(&mut self, mut points: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        self.pointBasicArrayList = points.clone();
    }
    

    pub fn createMatrix(&mut self) {
    }
    

    // throws Exception
    pub fn translate(&mut self, mut x: i32, mut y: i32) {
        let mut newBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut size: i32 = jcall!(self.pointBasicArrayList).size();
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        let mut secondPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = None;
        for index in (0..size) {
            secondPoint = { let java_value = ({ let erased = (jcall!(self.pointBasicArrayList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::GPoint::GPoint>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>) }) }).clone(); java_value };
            if jcall!(secondPoint).getX() != 1000 {
                jcall!(newBasicArrayList).add(crate::java_into_object(jcall!(pointFactory).createXY({ let java_argument = jcall!(secondPoint).getX() + x; java_argument }, jcall!(secondPoint).getY() + y)));
            } else {
                jcall!(newBasicArrayList).add(crate::java_into_object(secondPoint.clone()));
            }
        }
        self.pointBasicArrayList = newBasicArrayList.clone();
    }
    

    // throws Exception
    pub fn rotateToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = (((jcall!(angle).getValue()) as i32),); self.rotate(java_arguments.0) };
    }
    

    // throws Exception
    pub fn rotate(&mut self, mut angle: i32) {
        let mut newBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut secondPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = None;
        let mut y: i64 = 0_i64;
        let mut secondX: i64 = 0_i64;
        let mut secondY: i64 = 0_i64;
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = None;
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        let mut size: i32 = jcall!(self.pointBasicArrayList).size();
        let mut sin: i64 = 0_i64;
        let mut cos: i64 = 0_i64;
        for index in (0..size) {
            secondPoint = { let java_value = ({ let erased = (jcall!(self.pointBasicArrayList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::GPoint::GPoint>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>) }) }).clone(); java_value };
            if jcall!(secondPoint).getX() != 1000 {
                sin = { let java_value = (jcall!(self.noDecimalTrigTable).sin(angle.clone())).clone(); java_value };
                cos = { let java_value = (jcall!(self.noDecimalTrigTable).cos(angle.clone())).clone(); java_value };
                y = { let java_value = (((jcall!(secondPoint).getY()) as i64) * sin).clone(); java_value };
                secondX = { let java_value = ((((jcall!(secondPoint).getX()) as i64) * cos) - y).clone(); java_value };
                secondY = { let java_value = (({ let java_value = (((jcall!(secondPoint).getX()) as i64) * sin); java_value }) + (((jcall!(secondPoint).getY()) as i64) * cos)).clone(); java_value };
                point = { let java_value = (jcall!(pointFactory).createXY(((secondX) as i32) / 10000, ((secondY) as i32) / 10000)).clone(); java_value };
                jcall!(newBasicArrayList).add(crate::java_into_object(point.clone()));
            } else {
                jcall!(newBasicArrayList).add(crate::java_into_object(secondPoint.clone()));
            }
        }
        self.pointBasicArrayList = newBasicArrayList.clone();
    }
    

    // throws Exception
    pub fn mirror(&mut self, mut width: i32) {
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        let mut halfWidth: i32 = (width >> 1);
        let mut newBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut secondPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = None;
        let mut newX: i32 = 0;
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = None;
        let mut size: i32 = jcall!(self.pointBasicArrayList).size();
        for index in (0..size) {
            secondPoint = { let java_value = ({ let erased = (jcall!(self.pointBasicArrayList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::GPoint::GPoint>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>) }) }).clone(); java_value };
            if jcall!(secondPoint).getX() != 1000 {
                newX = 0;
                if jcall!(secondPoint).getX() > halfWidth {
                    newX = { let java_value = (halfWidth - (jcall!(secondPoint).getX() - halfWidth)).clone(); java_value };
                } else {
                    newX = { let java_value = (halfWidth + (halfWidth - jcall!(secondPoint).getX())).clone(); java_value };
                }
                point = { let java_value = (jcall!(pointFactory).createXY(newX.clone(), jcall!(secondPoint).getY())).clone(); java_value };
                jcall!(newBasicArrayList).add(crate::java_into_object(point.clone()));
            } else {
                jcall!(newBasicArrayList).add(crate::java_into_object(secondPoint.clone()));
            }
        }
        self.pointBasicArrayList = newBasicArrayList.clone();
    }
    

    pub fn getMatrix(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.pointBasicArrayList.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            pointBasicArrayList: None,
            noDecimalTrigTable: None,
        }
    }
}
pub trait BasicGraphicsPipelineDyn: std::any::Any {
    fn as_BasicGraphicsPipeline(&self) -> &BasicGraphicsPipeline;
    fn as_BasicGraphicsPipeline_mut(&mut self) -> &mut BasicGraphicsPipeline;
    fn setInitMatrix(&mut self, mut points: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { BasicGraphicsPipeline::setInitMatrix(self.as_BasicGraphicsPipeline_mut(), points) }
    fn createMatrix(&mut self) { BasicGraphicsPipeline::createMatrix(self.as_BasicGraphicsPipeline_mut()) }
    fn translate(&mut self, mut x: i32, mut y: i32) { BasicGraphicsPipeline::translate(self.as_BasicGraphicsPipeline_mut(), x, y) }
    fn rotateToAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { BasicGraphicsPipeline::rotateToAngle(self.as_BasicGraphicsPipeline_mut(), angle) }
    fn rotate(&mut self, mut angle: i32) { BasicGraphicsPipeline::rotate(self.as_BasicGraphicsPipeline_mut(), angle) }
    fn mirror(&mut self, mut width: i32) { BasicGraphicsPipeline::mirror(self.as_BasicGraphicsPipeline_mut(), width) }
    fn getMatrix(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { BasicGraphicsPipeline::getMatrix(self.as_BasicGraphicsPipeline_mut()) }
}
impl BasicGraphicsPipelineDyn for BasicGraphicsPipeline {
    fn as_BasicGraphicsPipeline(&self) -> &BasicGraphicsPipeline { self }
    fn as_BasicGraphicsPipeline_mut(&mut self) -> &mut BasicGraphicsPipeline { self }
}


