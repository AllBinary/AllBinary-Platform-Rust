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
// package org.allbinary.animation
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::vector::VectorInfo::VectorInfo;
use crate::java::lang::Exception::*;
use super::ProceduralAnimationInterfaceFactoryInterface::ProceduralAnimationInterfaceFactoryInterface;
use super::VectorAnimationFactoryInterface::VectorAnimationFactoryInterface;
use super::VectorExplosionGenerator::VectorExplosionGenerator;
use super::IndexedAnimation::IndexedAnimation;
use super::Animation::Animation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct IndependentVectorExplosionRotationAnimationFactory {
    pub framePoints: Vec<Vec<Vec<i32>>>,
    pub vectorInfo: Option<Rc<RefCell<VectorInfo>>>,
    pub basicColor: Option<Rc<RefCell<BasicColor>>>,
    pub vectorAnimationFactoryInterface: Option<Rc<RefCell<dyn VectorAnimationFactoryInterface>>>,
    pub vectorExplosionGenerator: Option<Rc<RefCell<VectorExplosionGenerator>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of IndependentVectorExplosionRotationAnimationFactory
impl crate::java::lang::JavaCycles::JavaTrace for IndependentVectorExplosionRotationAnimationFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vectorInfo, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vectorAnimationFactoryInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vectorExplosionGenerator, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vectorInfo);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vectorAnimationFactoryInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vectorExplosionGenerator);
    }
}

impl ProceduralAnimationInterfaceFactoryInterface for IndependentVectorExplosionRotationAnimationFactory {
    fn getInstanceAnimation(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getInstanceAnimation(self, animationInterface) }
}
impl crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface for IndependentVectorExplosionRotationAnimationFactory {
}

impl IndependentVectorExplosionRotationAnimationFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut vectorInfo: Option<Rc<RefCell<VectorInfo>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut vectorAnimationFactoryInterface: Option<Rc<RefCell<dyn VectorAnimationFactoryInterface>>>) -> Self {
        let mut this = Self {
            framePoints: Vec::new(),
            vectorInfo: None,
            basicColor: None,
            vectorAnimationFactoryInterface: None,
            vectorExplosionGenerator: None,
        };
        this.framePoints = ({ let java_field = jcall!(NullUtil::getInstance()).NULL_INT_ARRAY_ARRAY_ARRAY.clone(); java_field }).clone();
        this.vectorExplosionGenerator = VectorExplosionGenerator::getInstance();
        this.vectorInfo = vectorInfo.clone();
        this.basicColor = basicColor.clone();
        this.vectorAnimationFactoryInterface = vectorAnimationFactoryInterface.clone();
        this.init();
        this
    }

    pub fn new(mut vectorInfo: Option<Rc<RefCell<VectorInfo>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut vectorAnimationFactoryInterface: Option<Rc<RefCell<dyn VectorAnimationFactoryInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(vectorInfo, basicColor, vectorAnimationFactoryInterface)))))
    }
    

    // throws Exception
    pub fn init(&mut self) {
        self.framePoints = { let java_value = (jcall!(VectorRotationGenerator::VectorRotationGenerator::getInstance()).getInstance1(self.vectorInfo.clone())).clone(); java_value };
    }
    

    // throws Exception
    pub fn getInstanceAnimation(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        let mut frame: i32 = 0;
        if !crate::java::lang::JavaSelf::java_is_null(&(animationInterface)) {
            let mut rotationAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> = (animationInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            frame = { let java_value = (jcall!(rotationAnimationInterface).getFrame()).clone(); java_value };
        }
        let mut points: Vec<Vec<Vec<i32>>> = { let java_receiver = self.vectorExplosionGenerator.clone(); let java_arguments = (self.framePoints[(frame) as usize].clone(), 6, ({ let java_field = jcall!(self.vectorExplosionGenerator).ROTATION.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).getInstance3(java_arguments.0, java_arguments.1, java_arguments.2); java_result };
        return jcall!(self.vectorAnimationFactoryInterface).getInstance(points.clone(), self.basicColor.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ProceduralAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ProceduralAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::ProceduralAnimationInterfaceFactoryInterface::ProceduralAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " IndependentVectorExplosionRotationAnimationFactory ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            framePoints: Vec::new(),
            vectorInfo: None,
            basicColor: None,
            vectorAnimationFactoryInterface: None,
            vectorExplosionGenerator: None,
        }
    }
}

