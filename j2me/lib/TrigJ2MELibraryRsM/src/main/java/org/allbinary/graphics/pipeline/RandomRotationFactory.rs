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
use crate::org::allbinary::game::rand::MyRandomFactory::MyRandomFactory;
use crate::org::allbinary::math::AngleFactory::AngleFactory;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::java::lang::Exception::*;
use super::BasicGraphicsPipeline::BasicGraphicsPipeline;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RandomRotationFactory {
    pub myRandomFactory: Option<Rc<RefCell<MyRandomFactory>>>,
    pub angleFactory: Option<Rc<RefCell<AngleFactory>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RandomRotationFactory
impl crate::java::lang::JavaCycles::JavaTrace for RandomRotationFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myRandomFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.angleFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myRandomFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.angleFactory);
    }
}

pub static RandomRotationFactory_instance: crate::JavaStatic<Option<Rc<RefCell<RandomRotationFactory>>>> = crate::JavaStatic::new(|| RandomRotationFactory::new());

impl RandomRotationFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            myRandomFactory: None,
            angleFactory: None,
        };
        this.myRandomFactory = MyRandomFactory::getInstance();
        this.angleFactory = AngleFactory::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<RandomRotationFactory>>> {
        return RandomRotationFactory_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn getInstanceList(&mut self, mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut howMuch: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut graphicsPipe: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::pipeline::BasicGraphicsPipeline::BasicGraphicsPipelineDyn>>> = BasicGraphicsPipeline::new(vector.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::pipeline::BasicGraphicsPipeline::BasicGraphicsPipelineDyn>>);
        jcall!(graphicsPipe).createMatrix();
        jcall!(graphicsPipe).rotateToAngle({ let java_argument = crate::org::allbinary::math::AngleFactory::AngleFactory::getAtOnReference((self.angleFactory).clone(), { let java_argument = self.getNextRandomAngle(howMuch.clone()); java_argument }); java_argument });
        return jcall!(graphicsPipe).getMatrix();
    }
    

    pub fn getNextRandomAngle(&mut self, mut howMuch: i32) -> i32 {
        return jcall!(self.myRandomFactory).getNextInt(howMuch * 10);
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            myRandomFactory: None,
            angleFactory: None,
        }
    }
}

