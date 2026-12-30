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
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::java::lang::Exception::*;
use super::ProceduralAnimationInterfaceFactoryInterface::ProceduralAnimationInterfaceFactoryInterface;
use super::VectorExplosionGenerator::VectorExplosionGenerator;
use super::AnimationBehaviorFactory::AnimationBehaviorFactory;
use super::VectorAnimationInterface::VectorAnimationInterface;
use super::VectorRotationAnimation::VectorRotationAnimation;
use super::Animation::Animation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VectorExplosionAnimationFactory {
    pub vectorExplosionGenerator: Option<Rc<RefCell<VectorExplosionGenerator>>>,
    pub basicColor: Option<Rc<RefCell<BasicColor>>>,
    pub animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of VectorExplosionAnimationFactory
impl crate::java::lang::JavaCycles::JavaTrace for VectorExplosionAnimationFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.vectorExplosionGenerator, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationBehaviorFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.vectorExplosionGenerator);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationBehaviorFactory);
    }
}

impl ProceduralAnimationInterfaceFactoryInterface for VectorExplosionAnimationFactory {
    fn getInstanceAnimation(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getInstanceAnimation(self, animationInterface) }
}
impl crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface for VectorExplosionAnimationFactory {
}

impl VectorExplosionAnimationFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Self {
        let mut this = Self {
            vectorExplosionGenerator: None,
            basicColor: None,
            animationBehaviorFactory: None,
        };
        this.vectorExplosionGenerator = VectorExplosionGenerator::getInstance();
        this.basicColor = ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone();
        this.animationBehaviorFactory = animationBehaviorFactory.clone();
        { let java_arguments = (basicColor.clone(),); this.setBasicColorP(java_arguments.0) };
        this
    }

    pub fn new(mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(basicColor, animationBehaviorFactory)))))
    }
    

    // throws Exception
    pub fn getInstanceAnimation(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        let mut vectorRotationAnimationInterface: Option<Rc<RefCell<dyn VectorAnimationInterface>>> = { let reference = (animationInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn VectorAnimationInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut frame: i32 = jcall!(vectorRotationAnimationInterface).getFrame();
        let mut framePoints: Vec<Vec<i32>> = jcall!(vectorRotationAnimationInterface).getPoints(frame.clone());
        let mut points: Vec<Vec<Vec<i32>>> = { let java_receiver = self.vectorExplosionGenerator.clone(); let java_arguments = (framePoints.clone(), 6, ({ let java_field = jcall!(self.vectorExplosionGenerator).ROTATION.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).getInstance3(java_arguments.0, java_arguments.1, java_arguments.2); java_result };
        return VectorRotationAnimation::new(points.clone(), { let java_argument = self.getBasicColorP(); java_argument }, { let java_argument = jcall!(self.animationBehaviorFactory).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
    }
    

    pub fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        self.basicColor = basicColor.clone();
    }
    

    pub fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        return self.basicColor.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ProceduralAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ProceduralAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::ProceduralAnimationInterfaceFactoryInterface::ProceduralAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " VectorExplosionAnimationFactory ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            vectorExplosionGenerator: None,
            basicColor: None,
            animationBehaviorFactory: None,
        }
    }
}

