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
// package org.allbinary.animation.compound
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactory;
use crate::org::allbinary::animation::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface;
use crate::org::allbinary::animation::RotationAnimation::RotationAnimation;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use super::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactory;
use super::SimultaneousCompoundRotationAnimation::SimultaneousCompoundRotationAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct SimultaneousCompoundRotationAnimationInterfaceFactory {
    pub base: CompoundAnimationInterfaceFactory,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SimultaneousCompoundRotationAnimationInterfaceFactory
impl crate::java::lang::JavaCycles::JavaTrace for SimultaneousCompoundRotationAnimationInterfaceFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl AnimationInterfaceFactoryInterface for SimultaneousCompoundRotationAnimationInterfaceFactory {
    fn getInstance(&mut self, p1: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactory::getInstance(crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactoryDyn::as_CompoundAnimationInterfaceFactory_mut(self), p1) }
    fn setInitialScale(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::media::ScaleProperties::ScaleProperties>>>) { crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactory::setInitialScale(crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactoryDyn::as_CompoundAnimationInterfaceFactory_mut(self), p1) }
}
impl crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface for SimultaneousCompoundRotationAnimationInterfaceFactory {
}

impl SimultaneousCompoundRotationAnimationInterfaceFactory {
    

    pub fn new_struct(mut basicAnimationInterfaceFactoryInterfaceArray: Vec<Option<Rc<RefCell<dyn AnimationInterfaceFactoryInterface>>>>, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(basicAnimationInterfaceFactoryInterfaceArray, animationBehaviorFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut basicAnimationInterfaceFactoryInterfaceArray: Vec<Option<Rc<RefCell<dyn AnimationInterfaceFactoryInterface>>>>, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) {
        let this: &mut Self = self;
    this.base = CompoundAnimationInterfaceFactory::new_struct(basicAnimationInterfaceFactoryInterfaceArray.clone(), animationBehaviorFactory.clone());
        // super(...) is in the struct literal above
        if match (&animationBehaviorFactory, &AnimationBehaviorFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            ForcedLogUtil::log(String::from("Using default AnimationBehaviorFactory with IndexedAnimationFactory"), crate::java_into_object(String::from(std::any::type_name::<Self>())));
        }
    }

    pub fn new(mut basicAnimationInterfaceFactoryInterfaceArray: Vec<Option<Rc<RefCell<dyn AnimationInterfaceFactoryInterface>>>>, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(basicAnimationInterfaceFactoryInterfaceArray, animationBehaviorFactory);
        this
    }
    

    pub fn createArray(&mut self, mut size: i32) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>> {
        return vec![None; (size) as usize];
    }
    

    pub fn createAnimation(&mut self, mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        return SimultaneousCompoundRotationAnimation::new((animationInterfaceArray).clone().into_iter().map(|java_element| java_element.map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::animation::RotationAnimation::RotationAnimationDyn>> { panic!("ClassCastException: a Rust trait object of Animation cannot be cast to RotationAnimation") })).collect::<Vec<_>>(), { let java_argument = jcall!(self.animationBehaviorFactory).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn AnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn AnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " SimultaneousCompoundRotationAnimationInterfaceFactory CompoundAnimationInterfaceFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactoryDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " SimultaneousCompoundRotationAnimationInterfaceFactory CompoundAnimationInterfaceFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactoryDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CompoundAnimationInterfaceFactory::default_struct(),
        }
    }
}
impl std::ops::Deref for SimultaneousCompoundRotationAnimationInterfaceFactory {
    type Target = CompoundAnimationInterfaceFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SimultaneousCompoundRotationAnimationInterfaceFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactoryDyn for SimultaneousCompoundRotationAnimationInterfaceFactory {
    fn as_CompoundAnimationInterfaceFactory(&self) -> &crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactory { &self.base }
    fn as_CompoundAnimationInterfaceFactory_mut(&mut self) -> &mut crate::org::allbinary::animation::compound::CompoundAnimationInterfaceFactory::CompoundAnimationInterfaceFactory { &mut self.base }
    fn createArray(&mut self, mut size: i32) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>> { Self::createArray(self, size) }
    fn createAnimation(&mut self, mut animationInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::createAnimation(self, animationInterfaceArray) }
}


