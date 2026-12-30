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
use crate::javax::microedition::media::Player::Player;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactory;
use crate::org::allbinary::animation::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface;
use crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation;
use crate::org::allbinary::animation::caption::CaptionIndexedAnimation::CaptionIndexedAnimation;
use crate::org::allbinary::animation::image::ImageAnimation::ImageAnimation;
use crate::org::allbinary::graphics::color::BasicColorUtil::BasicColorUtil;
use crate::org::allbinary::image::AnimationFactoryImageScaleUtil::AnimationFactoryImageScaleUtil;
use crate::org::allbinary::image::sprite::AnimationFactorySpriteScaleUtil::AnimationFactorySpriteScaleUtil;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::media::ScaleProperties::ScaleProperties;
use crate::org::allbinary::media::audio::Sound::Sound;
use crate::java::lang::Exception::*;
use super::SpriteIndexedAnimation::SpriteIndexedAnimation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ImageCaptionIndexedAnimationFactory {
    pub animationFactoryImageScaleUtil: Option<Rc<RefCell<AnimationFactoryImageScaleUtil>>>,
    pub animationFactorySpriteScaleUtil: Option<Rc<RefCell<AnimationFactorySpriteScaleUtil>>>,
    pub captionImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>,
    pub spriteMovieImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>,
    pub frameWidth: i32,
    pub frameHeight: i32,
    pub captionDx: i32,
    pub captionDy: i32,
    pub dx: i32,
    pub dy: i32,
    pub time: i32,
    pub soundInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>,
    pub scaleProperties: Option<Rc<RefCell<ScaleProperties>>>,
    pub animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImageCaptionIndexedAnimationFactory
impl crate::java::lang::JavaCycles::JavaTrace for ImageCaptionIndexedAnimationFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationFactoryImageScaleUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationFactorySpriteScaleUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.captionImage, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.spriteMovieImage, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.soundInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.scaleProperties, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationBehaviorFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationFactoryImageScaleUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationFactorySpriteScaleUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.captionImage);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.spriteMovieImage);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.soundInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.scaleProperties);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationBehaviorFactory);
    }
}

impl AnimationInterfaceFactoryInterface for ImageCaptionIndexedAnimationFactory {
    fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getInstance(self, instanceId) }
    fn setInitialScale(&mut self, mut scaleProperties: Option<Rc<RefCell<ScaleProperties>>>) { Self::setInitialScale(self, scaleProperties) }
}
impl crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface for ImageCaptionIndexedAnimationFactory {
}

impl ImageCaptionIndexedAnimationFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut captionImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut spriteMovieImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut soundInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>, mut frameWidth: i32, mut frameHeight: i32, mut captionDx: i32, mut captionDy: i32, mut dx: i32, mut dy: i32, mut time: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(captionImage, spriteMovieImage, soundInterface, frameWidth, frameHeight, captionDx, captionDy, dx, dy, time, animationBehaviorFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut captionImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut spriteMovieImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut soundInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>, mut frameWidth: i32, mut frameHeight: i32, mut captionDx: i32, mut captionDy: i32, mut dx: i32, mut dy: i32, mut time: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) {
        let this: &mut Self = self;
        this.animationFactoryImageScaleUtil = AnimationFactoryImageScaleUtil::getInstance();
        this.animationFactorySpriteScaleUtil = AnimationFactorySpriteScaleUtil::getInstance();
        this.scaleProperties = crate::org::allbinary::media::ScaleProperties::ScaleProperties_instance.with(Clone::clone).clone();
        if match (&animationBehaviorFactory, &AnimationBehaviorFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            ForcedLogUtil::log(String::from("Using default AnimationBehaviorFactory with IndexedAnimationFactory"), crate::java_into_object(String::from(std::any::type_name::<Self>())));
        }
        this.captionImage = captionImage.clone();
        this.spriteMovieImage = spriteMovieImage.clone();
        this.frameWidth = frameWidth.clone();
        this.frameHeight = frameHeight.clone();
        this.captionDx = captionDx.clone();
        this.captionDy = captionDy.clone();
        this.dx = dx.clone();
        this.dy = dy.clone();
        this.time = time.clone();
        this.soundInterface = soundInterface.clone();
        this.animationBehaviorFactory = animationBehaviorFactory.clone();
    }

    pub fn new(mut captionImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut spriteMovieImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut soundInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>, mut frameWidth: i32, mut frameHeight: i32, mut captionDx: i32, mut captionDy: i32, mut dx: i32, mut dy: i32, mut time: i32, mut animationBehaviorFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::AnimationBehaviorFactory::AnimationBehaviorFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(captionImage, spriteMovieImage, soundInterface, frameWidth, frameHeight, captionDx, captionDy, dx, dy, time, animationBehaviorFactory);
        this
    }
    

    // throws Exception
    pub fn getInstance(&mut self, mut instanceId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        let mut scaledImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = { let java_receiver = self.animationFactoryImageScaleUtil.clone(); let java_arguments = (self.captionImage.clone(), { let java_argument = { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getWidth(jcall!(self.captionImage)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getHeight(jcall!(self.captionImage)) }; java_argument }, ({ let java_field = jcall!(self.scaleProperties).scaleWidth.clone(); java_field }).clone(), ({ let java_field = jcall!(self.scaleProperties).scaleHeight.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).createImage(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4); java_result };
        let mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> = ImageAnimation::new(scaledImage.clone(), { let java_argument = jcall!(self.animationBehaviorFactory).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
        let mut sprite: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::game::Sprite::SpriteDyn>>> = jcall!(self.animationFactorySpriteScaleUtil).createImage(self.spriteMovieImage.clone(), self.frameWidth.clone(), self.frameHeight.clone(), ({ let java_field = jcall!(self.scaleProperties).scaleWidth.clone(); java_field }).clone(), ({ let java_field = jcall!(self.scaleProperties).scaleHeight.clone(); java_field }).clone());
        let mut movieIndexedAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>> = SpriteIndexedAnimation::new(sprite.clone(), self.spriteMovieImage.clone(), { let java_argument = ({ let java_field = jcall!(BasicColorUtil::getInstance()).ZERO_ARRAY.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(self.animationBehaviorFactory).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>);
        let mut player: Option<Rc<RefCell<dyn Player>>> = { let java_arguments = (); crate::org::allbinary::media::audio::SoundInterface::SoundInterface::getPlayerP(jcall!(self.soundInterface)) };
        if crate::java::lang::JavaSelf::java_is_null(&(player)) {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("Sound Was not Initialized"))));
        }
        return CaptionIndexedAnimation::new(animationInterface.clone(), movieIndexedAnimationInterface.clone(), player.clone(), self.captionDx.clone(), self.captionDy.clone(), self.dx.clone(), self.dy.clone(), self.time.clone(), { let java_argument = jcall!(self.animationBehaviorFactory).getOrCreateInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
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
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ImageCaptionIndexedAnimationFactory ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            animationFactoryImageScaleUtil: None,
            animationFactorySpriteScaleUtil: None,
            captionImage: None,
            spriteMovieImage: None,
            frameWidth: 0,
            frameHeight: 0,
            captionDx: 0,
            captionDy: 0,
            dx: 0,
            dy: 0,
            time: 0,
            soundInterface: None,
            scaleProperties: None,
            animationBehaviorFactory: None,
        }
    }
}

