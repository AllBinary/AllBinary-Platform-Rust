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
// package org.allbinary.logic.util.cache
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::jsinterop::annotations::JsType;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::jsinterop::annotations::JsMethod;
use crate::jsinterop::annotations::JsProperty;
use crate::java::lang::Exception::*;
use super::AllBinaryObjectFactoryInterface::AllBinaryObjectFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BaseCircularPool {
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub OBJECT_ARRAY: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BaseCircularPool
impl crate::java::lang::JavaCycles::JavaTrace for BaseCircularPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OBJECT_ARRAY, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OBJECT_ARRAY);
    }
}


impl BaseCircularPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            circularIndexUtil: None,
            OBJECT_ARRAY: Vec::new(),
        };
        this.circularIndexUtil = crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil_NULL_CIRCULAR_INDEX_UTIL.with(Clone::clone).clone();
        this.OBJECT_ARRAY = ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT_ARRAY.clone(); java_field }).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    // synchronized
    pub fn getNextInstance(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = self.OBJECT_ARRAY[(jcall!(self.circularIndexUtil).getIndex()) as usize].clone();
        jcall!(self.circularIndexUtil).next();
        return anyType.clone();
    }
    

    pub fn init(&mut self, mut allBinaryObjectFactoryInterface: Option<Rc<RefCell<dyn AllBinaryObjectFactoryInterface>>>) {
        jcall!(self.circularIndexUtil).setIndex(0);
        let mut size: i32 = jcall!(self.circularIndexUtil).getSize();
        for index in (0..size) {
            { let java_index = (index) as usize; self.OBJECT_ARRAY[java_index] = jcall!(allBinaryObjectFactoryInterface).getInstance(); };
        }
    }
    

    // throws Exception
    pub fn getInstance(&mut self, mut index: i32) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        return self.OBJECT_ARRAY[(index) as usize].clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            circularIndexUtil: None,
            OBJECT_ARRAY: Vec::new(),
        }
    }
}
pub trait BaseCircularPoolDyn: std::any::Any {
    fn as_BaseCircularPool(&self) -> &BaseCircularPool;
    fn as_BaseCircularPool_mut(&mut self) -> &mut BaseCircularPool;
    fn getNextInstance(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { BaseCircularPool::getNextInstance(self.as_BaseCircularPool_mut()) }
    fn init(&mut self, mut allBinaryObjectFactoryInterface: Option<Rc<RefCell<dyn AllBinaryObjectFactoryInterface>>>) { BaseCircularPool::init(self.as_BaseCircularPool_mut(), allBinaryObjectFactoryInterface) }
    fn getInstance(&mut self, mut index: i32) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { BaseCircularPool::getInstance(self.as_BaseCircularPool_mut(), index) }
}
impl BaseCircularPoolDyn for BaseCircularPool {
    fn as_BaseCircularPool(&self) -> &BaseCircularPool { self }
    fn as_BaseCircularPool_mut(&mut self) -> &mut BaseCircularPool { self }
}


