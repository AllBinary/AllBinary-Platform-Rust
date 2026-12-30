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
// package org.allbinary.media.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureFactory::OpenGLFeatureFactory;
use crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::eclipse::swt::graphics::GC::GC;
use crate::org::microemu::device::swt::SwtImmutableImage::SwtImmutableImage;
use crate::org::microemu::device::swt::SwtMutableImage::SwtMutableImage;
use crate::java::lang::Exception::*;
use super::ImageSwtRotationUtil::ImageSwtRotationUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ImageRotationUtil {
    pub imageSwtRotationUtil: Option<Rc<RefCell<ImageSwtRotationUtil>>>,
    pub features: Option<Rc<RefCell<Features>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImageRotationUtil
impl crate::java::lang::JavaCycles::JavaTrace for ImageRotationUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.imageSwtRotationUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.features, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.imageSwtRotationUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.features);
    }
}

pub static ImageRotationUtil_instance: crate::JavaStatic<Option<Rc<RefCell<ImageRotationUtil>>>> = crate::JavaStatic::new(|| ImageRotationUtil::new());

impl ImageRotationUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ImageRotationUtil>>> {
        return ImageRotationUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            imageSwtRotationUtil: None,
            features: None,
        };
        this.imageSwtRotationUtil = ImageSwtRotationUtil::getInstance();
        this.features = Features::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn rotateImage(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut totalAngle: i32) {
        let mut originalImage2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = originalImage.clone();
        if { let java_receiver = self.features.clone(); let java_arguments = (({ let java_field = jcall!(OpenGLFeatureFactory::getInstance()).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
            if { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getType(jcall!(image)) } >= crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage_TYPE.with(Clone::clone) {
                let mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>> = SwtOpenGLESImageBridge::SwtOpenGLESImageBridge::getOpenGLESImage(image.clone());
                jcall!(({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().openGLESImageProperties.clone(); java_field })).angle = totalAngle.clone();
                return;
            } else {
                PreLogUtil::put(format!("{}{}", format!("{}{}", format!("{}{}", String::from("OpenGL but image is: "), { match (image).clone() { Some(java_reference) => format!("{:p}", Rc::as_ptr(&java_reference)), None => String::from("null") } }), String::from(" type: ")), { let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getType(jcall!(image)) }), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("rotateImage"));
            }
        }
        let mut originalSwtImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> = ({ let erased = ({ let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getImage(jcall!(originalImage2)) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::javax::microedition::lcdui::Image::Image>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>) }) });
        let mut gc: Option<Rc<RefCell<GC>>> = None;
        let mut copySwtImage: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>> = None;
        if jcall!(image).isMutable() {
            let mut swtImage: Option<Rc<RefCell<SwtMutableImage>>> = (image).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtMutableImage>() }, "ClassCastException: not a SwtMutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtMutableImage>) } });
            copySwtImage = { let java_value = ({ let erased = ({ let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getImage(jcall!(swtImage)) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::javax::microedition::lcdui::Image::Image>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Image::ImageDyn>>) }) }).clone(); java_value };
            gc = { let java_value = (jcall!(swtImage).getGc()).clone(); java_value };
            jcall!(self.imageSwtRotationUtil).rotateImage(originalSwtImage.clone(), copySwtImage.clone(), gc.clone(), totalAngle.clone());
        } else {
            PreLogUtil::put(format!("{}{}", String::from("No rotation for: "), { match (image).clone() { Some(java_reference) => format!("{:p}", Rc::as_ptr(&java_reference)), None => panic!("NullPointerException") } }), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("rotateImage"));
        }
    }
    

    // throws Exception
    pub fn createRotatedImage(&mut self, mut originalImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut rotationInDegrees: i32) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        return originalImage.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ImageRotationUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            imageSwtRotationUtil: None,
            features: None,
        }
    }
}

