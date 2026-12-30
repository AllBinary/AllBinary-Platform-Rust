// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.animation.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactory;
use crate::org::allbinary::animation::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface;
use crate::org::allbinary::image::ImageCacheFactory::ImageCacheFactory;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::media::ScaleProperties::ScaleProperties;
use crate::java::lang::Exception::*;
use super::BaseImageAnimationFactory::BaseImageAnimationFactory;
use super::LazyImageRotationAnimation::LazyImageRotationAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LazyImageRotationAnimationFactory {
    pub layoutIndex: i32,
    pub animationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>>>,
    pub scaleProperties: Option<Rc<RefCell<ScaleProperties>>>,
}

impl AnimationInterfaceFactoryInterface for LazyImageRotationAnimationFactory {
    fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getInstance(self, instanceId) }
    fn setInitialScale(&mut self, mut scaleProperties: Option<Rc<RefCell<ScaleProperties>>>) { Self::setInitialScale(self, scaleProperties) }
}
impl crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface for LazyImageRotationAnimationFactory {
}

impl LazyImageRotationAnimationFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut layoutIndex: i32, mut associatedLazyAnimationId: i32, mut animationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(layoutIndex, associatedLazyAnimationId, animationInterfaceFactoryInterface);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut layoutIndex: i32, mut associatedLazyAnimationId: i32, mut animationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>>>) {
        let this: &mut Self = self;
        this.scaleProperties = crate::org::allbinary::media::ScaleProperties::ScaleProperties_instance.with(Clone::clone).clone();
        this.layoutIndex = layoutIndex.clone();
        this.animationInterfaceFactoryInterface = animationInterfaceFactoryInterface.clone();
        jcall!(ImageCacheFactory::getInstance()).as_ImageCache_mut().hasAnyLazyAnimationFactories = true;
        if match (&({ let java_field = jcall!(this.animationInterfaceFactoryInterface).as_BaseImageAnimationFactory_mut().animationBehaviorFactory.clone(); java_field }), &AnimationBehaviorFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            ForcedLogUtil::log(String::from("Using default AnimationBehaviorFactory with IndexedAnimationFactory"), crate::java_into_object(String::from(std::any::type_name::<Self>())));
        }
    }

    pub fn new(mut layoutIndex: i32, mut associatedLazyAnimationId: i32, mut animationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(layoutIndex, associatedLazyAnimationId, animationInterfaceFactoryInterface);
        this
    }
    

    // throws Exception
    pub fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        if jcall!({ let java_arguments = (); crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn::getImage(jcall!(self.animationInterfaceFactoryInterface)) }).isReady() {
            { let java_arguments = (self.scaleProperties.clone(),); crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn::setInitialScale(jcall!(self.animationInterfaceFactoryInterface), java_arguments.0) };
            return { let java_arguments = (instanceId.clone(),); crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn::getInstance(jcall!(self.animationInterfaceFactoryInterface), java_arguments.0) };
        } else {
            return LazyImageRotationAnimation::new(self.layoutIndex.clone(), instanceId.clone(), self.scaleProperties.clone(), self.animationInterfaceFactoryInterface.clone(), { let java_argument = jcall!(({ let java_field = jcall!(self.animationInterfaceFactoryInterface).as_BaseImageAnimationFactory_mut().animationBehaviorFactory.clone(); java_field })).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
        }
    }
    

    pub fn setInitialScale(&mut self, mut scaleProperties: Option<Rc<RefCell<ScaleProperties>>>) {
        self.scaleProperties = scaleProperties.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn AnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn AnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " LazyImageRotationAnimationFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::LazyImageRotationAnimationFactory::LazyImageRotationAnimationFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::LazyImageRotationAnimationFactory::LazyImageRotationAnimationFactoryDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            layoutIndex: 0,
            animationInterfaceFactoryInterface: None,
            scaleProperties: None,
        }
    }
}
pub trait LazyImageRotationAnimationFactoryDyn: std::any::Any {
    fn as_LazyImageRotationAnimationFactory(&self) -> &LazyImageRotationAnimationFactory;
    fn as_LazyImageRotationAnimationFactory_mut(&mut self) -> &mut LazyImageRotationAnimationFactory;
    fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { LazyImageRotationAnimationFactory::getInstance(self.as_LazyImageRotationAnimationFactory_mut(), instanceId) }
    fn setInitialScale(&mut self, mut scaleProperties: Option<Rc<RefCell<ScaleProperties>>>) { LazyImageRotationAnimationFactory::setInitialScale(self.as_LazyImageRotationAnimationFactory_mut(), scaleProperties) }
}
impl LazyImageRotationAnimationFactoryDyn for LazyImageRotationAnimationFactory {
    fn as_LazyImageRotationAnimationFactory(&self) -> &LazyImageRotationAnimationFactory { self }
    fn as_LazyImageRotationAnimationFactory_mut(&mut self) -> &mut LazyImageRotationAnimationFactory { self }
}


