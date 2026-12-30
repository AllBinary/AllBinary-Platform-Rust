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
// package org.allbinary.animation.image.sprite
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Image::Image;
use crate::javax::microedition::lcdui::game::Sprite::Sprite;
use crate::org::allbinary::AndroidUtil::AndroidUtil;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactory;
use crate::org::allbinary::animation::ProceduralAnimationInterfaceFactoryInterface::ProceduralAnimationInterfaceFactoryInterface;
use crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorUtil::BasicColorUtil;
use crate::org::allbinary::image::sprite::AnimationFactorySpriteScaleUtil::AnimationFactorySpriteScaleUtil;
use crate::org::allbinary::logic::math::PrimitiveIntUtil::PrimitiveIntUtil;
use crate::java::lang::Exception::*;
use super::SpriteIndexedAnimation::SpriteIndexedAnimation;
use super::AdjustedSpriteIndexedAnimation::AdjustedSpriteIndexedAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SpriteIndexedAnimationFactory {
    pub base: BaseImageAnimationFactory,
    pub animationFactorySpriteScaleUtil: Option<Rc<RefCell<AnimationFactorySpriteScaleUtil>>>,
    pub basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SpriteIndexedAnimationFactory
impl crate::java::lang::JavaCycles::JavaTrace for SpriteIndexedAnimationFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationFactorySpriteScaleUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorArray, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationFactorySpriteScaleUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorArray);
    }
}

impl ProceduralAnimationInterfaceFactoryInterface for SpriteIndexedAnimationFactory {
    fn getInstanceAnimation(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getInstanceAnimation(self, animationInterface) }
}
impl crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface for SpriteIndexedAnimationFactory {
}
impl crate::org::allbinary::animation::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface for SpriteIndexedAnimationFactory {
    fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getInstance(self, instanceId) }
    fn setInitialScale(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::media::ScaleProperties::ScaleProperties>>>) { crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactory::setInitialScale(crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn::as_BaseImageAnimationFactory_mut(self), p1) }
}

impl SpriteIndexedAnimationFactory {
    

    // throws Exception
    pub fn createCWHDXY(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut width: i32, mut height: i32, mut dx: i32, mut dy: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Option<Rc<RefCell<SpriteIndexedAnimationFactory>>> {
        return SpriteIndexedAnimationFactory::new(image.clone(), basicColorArray.clone(), { let java_argument = PrimitiveIntUtil::getArrayInstance(); java_argument }, width.clone(), height.clone(), dx.clone(), dy.clone(), animationBehaviorFactory.clone());
    }
    

    // throws Exception
    pub fn createCWH(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut width: i32, mut height: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Option<Rc<RefCell<SpriteIndexedAnimationFactory>>> {
        let mut spriteIndexedAnimationFactory: Option<Rc<RefCell<SpriteIndexedAnimationFactory>>> = SpriteIndexedAnimationFactory::new(image.clone(), basicColorArray.clone(), { let java_argument = PrimitiveIntUtil::getArrayInstance(); java_argument }, width.clone(), height.clone(), 0, 0, animationBehaviorFactory.clone());
        jcall!(spriteIndexedAnimationFactory).initHWH();
        return spriteIndexedAnimationFactory.clone();
    }
    

    // throws Exception
    pub fn createWH(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut width: i32, mut height: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Option<Rc<RefCell<SpriteIndexedAnimationFactory>>> {
        return SpriteIndexedAnimationFactory::new(image.clone(), { let java_argument = ({ let java_field = jcall!(BasicColorUtil::getInstance()).ZERO_ARRAY.clone(); java_field }).clone(); java_argument }, { let java_argument = PrimitiveIntUtil::getArrayInstance(); java_argument }, width.clone(), height.clone(), 0, 0, animationBehaviorFactory.clone());
    }
    

    pub fn new_struct(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut sequenceArray: Vec<i32>, mut width: i32, mut height: i32, mut dx: i32, mut dy: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Self {
        let mut this = Self {
            base: BaseImageAnimationFactory::new_struct(image.clone(), sequenceArray.clone(), width.clone(), height.clone(), dx.clone(), dy.clone(), animationBehaviorFactory.clone()),
            animationFactorySpriteScaleUtil: None,
            basicColorArray: Vec::new(),
        };
        this.animationFactorySpriteScaleUtil = AnimationFactorySpriteScaleUtil::getInstance();
        this.basicColorArray = ({ let java_field = jcall!(BasicColorUtil::getInstance()).ZERO_ARRAY.clone(); java_field }).clone();
        // super(...) is in the struct literal above
        this.basicColorArray = basicColorArray.clone();
        this
    }

    pub fn new(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut basicColorArray: Vec<Option<Rc<RefCell<BasicColor>>>>, mut sequenceArray: Vec<i32>, mut width: i32, mut height: i32, mut dx: i32, mut dy: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(image, basicColorArray, sequenceArray, width, height, dx, dy, animationBehaviorFactory)))))
    }
    

    pub fn initHWH(&mut self) {
        jcall!(self.animationFactoryInitializationVisitor).dx = -(({ let java_field = jcall!(self.animationFactoryInitializationVisitor).width.clone(); java_field }) >> 2);
        jcall!(self.animationFactoryInitializationVisitor).dy = -(({ let java_field = jcall!(self.animationFactoryInitializationVisitor).height.clone(); java_field }) >> 2);
        if AndroidUtil::isAndroid() {
            jcall!(self.animationFactoryInitializationVisitor).dx += 3;
        }
    }
    

    // throws Exception
    pub fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        let mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>> = { let java_receiver = self.animationFactorySpriteScaleUtil.clone(); let java_arguments = ({ let java_argument = self.getImage(); java_argument }, ({ let java_field = jcall!(self.animationFactoryInitializationVisitor).width.clone(); java_field }).clone(), ({ let java_field = jcall!(self.animationFactoryInitializationVisitor).height.clone(); java_field }).clone(), ({ let java_field = jcall!(self.scaleProperties).scaleWidth.clone(); java_field }).clone(), ({ let java_field = jcall!(self.scaleProperties).scaleHeight.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).createImage(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4); java_result };
        if ({ let java_field = jcall!(self.animationFactoryInitializationVisitor).dx.clone(); java_field }) != 0 || ({ let java_field = jcall!(self.animationFactoryInitializationVisitor).dy.clone(); java_field }) != 0 {
            return AdjustedSpriteIndexedAnimation::new(sprite.clone(), { let java_argument = self.getImage(); java_argument }, self.basicColorArray.clone(), ({ let java_field = jcall!(self.animationFactoryInitializationVisitor).dx.clone(); java_field }).clone(), ({ let java_field = jcall!(self.animationFactoryInitializationVisitor).dy.clone(); java_field }).clone(), { let java_argument = jcall!(self.animationBehaviorFactory).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
        } else {
            return SpriteIndexedAnimation::new(sprite.clone(), { let java_argument = self.getImage(); java_argument }, self.basicColorArray.clone(), { let java_argument = jcall!(self.animationBehaviorFactory).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
        }
    }
    

    // throws Exception
    pub fn getInstanceAnimation(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        return self.getInstance(0);
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ProceduralAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ProceduralAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::ProceduralAnimationInterfaceFactoryInterface::ProceduralAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " SpriteIndexedAnimationFactory BaseImageAnimationFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " SpriteIndexedAnimationFactory BaseImageAnimationFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BaseImageAnimationFactory::default_struct(),
            animationFactorySpriteScaleUtil: None,
            basicColorArray: Vec::new(),
        }
    }
}
impl std::ops::Deref for SpriteIndexedAnimationFactory {
    type Target = BaseImageAnimationFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SpriteIndexedAnimationFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactoryDyn for SpriteIndexedAnimationFactory {
    fn as_BaseImageAnimationFactory(&self) -> &crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactory { &self.base }
    fn as_BaseImageAnimationFactory_mut(&mut self) -> &mut crate::org::allbinary::animation::image::BaseImageAnimationFactory::BaseImageAnimationFactory { &mut self.base }
    fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getInstance(self, instanceId) }
}


