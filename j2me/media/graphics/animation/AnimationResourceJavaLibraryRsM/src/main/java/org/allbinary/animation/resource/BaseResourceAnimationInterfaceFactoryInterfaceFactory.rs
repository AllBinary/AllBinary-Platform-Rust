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
// package org.allbinary.animation.resource
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface;
use crate::org::allbinary::animation::NullAnimationFactory::NullAnimationFactory;
use crate::org::allbinary::game::resource::ResourceLoadingLevelFactory::ResourceLoadingLevelFactory;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::RectangleFactory::RectangleFactory;
use crate::org::allbinary::image::ImageCache::ImageCache;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;
use super::FeatureResourceAnimationInterfaceFactoryInterface::FeatureResourceAnimationInterfaceFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub rectangleHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub rectangleArrayOfArraysHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub name: String,
    pub initialized: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BaseResourceAnimationInterfaceFactoryInterfaceFactory
impl crate::java::lang::JavaCycles::JavaTrace for BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rectangleHashtable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rectangleArrayOfArraysHashtable, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rectangleHashtable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rectangleArrayOfArraysHashtable);
    }
}

impl FeatureResourceAnimationInterfaceFactoryInterface for BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    fn getHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getHashtable(self) }
}
impl crate::org::allbinary::animation::resource::ResourceAnimationInterfaceFactoryInterface::ResourceAnimationInterfaceFactoryInterface for BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    fn getBasicAnimationInterfaceFactoryInstance(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>> { Self::getBasicAnimationInterfaceFactoryInstance(self, resource) }
}
impl crate::org::allbinary::game::resource::RectangleResourceFactoryInterface::RectangleResourceFactoryInterface for BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    fn getRectangle(&mut self, mut resource: String) -> Option<Rc<RefCell<Rectangle>>> { Self::getRectangle(self, resource) }
    fn getRectangleArrayOfArrays(&mut self, mut resource: String) -> Vec<Vec<Option<Rc<RefCell<Rectangle>>>>> { Self::getRectangleArrayOfArrays(self, resource) }
}
impl crate::org::allbinary::game::configuration::feature::GameFeatureControlledInterface::GameFeatureControlledInterface for BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    fn init(&mut self, mut level: i32) { Self::init(self, level) }
    fn isFeature(&mut self) -> bool { Self::isFeature(self) }
    fn isLoadingLevel(&mut self, mut level: i32) -> bool { Self::isLoadingLevel(self, level) }
}

impl BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    

    pub fn new_struct(mut name: String, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut rectangleHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut rectangleArrayHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            hashtable: None,
            rectangleHashtable: None,
            rectangleArrayOfArraysHashtable: None,
            name: String::new(),
            initialized: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.hashtable = hashtable.clone();
        this.rectangleHashtable = rectangleHashtable.clone();
        this.rectangleArrayOfArraysHashtable = rectangleArrayHashtable.clone();
        this.name = name.clone();
        this
    }

    pub fn new(mut name: String, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut rectangleHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut rectangleArrayHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(name, hashtable, rectangleHashtable, rectangleArrayHashtable)))))
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
    

    // throws Exception
    pub fn init(&mut self, mut level: i32) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Available List of Animations: ")).append({ let java_argument = jcall!(self.hashtable).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        { let java_arguments = (true,); crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn::setInitialized(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn initImageCache(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut level: i32) {
    }
    

    // throws Exception
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn add(&mut self, mut resource: String, mut animationInterfaceFactoryInterface: Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>>) {
        if jcall!(self.hashtable).containsKey(crate::java_into_object(crate::java_into_object((resource).clone()))) {
            panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Resource Already Created: ")).append(resource.clone()).toString(); java_argument })));
        }
        jcall!(self.hashtable).put(crate::java_into_object(resource.clone()), crate::java::lang::JavaSelf::java_box_reference(animationInterfaceFactoryInterface.clone()));
    }
    

    // throws Exception
    pub fn getBasicAnimationInterfaceFactoryInstance(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>> {
        let mut basicAnimationInterfaceFactoryInterfaceCanBeNull: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(self.hashtable).get(crate::java_into_object(resource.clone()));
        if crate::java::lang::JavaSelf::java_is_null(&(basicAnimationInterfaceFactoryInterfaceCanBeNull)) {
            return unsafe { crate::org::allbinary::animation::NullAnimationFactory::NullAnimationFactory_NULL_NOT_FOR_USE_ANIMATION_FACTORY.clone() }.clone().map(|reference| reference as Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>);
        }
        return { let java_object = (basicAnimationInterfaceFactoryInterfaceCanBeNull).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>>>().expect("ClassCastException").clone() }) };
    }
    

    // throws Exception
    pub fn getRectangle(&mut self, mut resource: String) -> Option<Rc<RefCell<Rectangle>>> {
        let mut rectangleCanBeNull: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(self.rectangleHashtable).get(crate::java_into_object(resource.clone()));
        if crate::java::lang::JavaSelf::java_is_null(&(rectangleCanBeNull)) {
            return crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_SINGLETON.with(Clone::clone).clone();
        }
        return { let java_object = (rectangleCanBeNull).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<Rectangle>>>>().expect("ClassCastException").clone() }) };
    }
    

    // throws Exception
    pub fn addRectangle(&mut self, mut resource: String, mut rectangle: Option<Rc<RefCell<Rectangle>>>) {
        jcall!(self.rectangleHashtable).put(crate::java_into_object(resource.clone()), crate::java::lang::JavaSelf::java_box_reference(rectangle.clone()));
    }
    

    // throws Exception
    pub fn getRectangleArrayOfArrays(&mut self, mut resource: String) -> Vec<Vec<Option<Rc<RefCell<Rectangle>>>>> {
        let mut valueCanBeNull: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(self.rectangleArrayOfArraysHashtable).get(crate::java_into_object(resource.clone()));
        if !crate::java::lang::JavaSelf::java_is_null(&(valueCanBeNull)) {
            let mut rectangleArrayOfArrays: Vec<Vec<Option<Rc<RefCell<Rectangle>>>>> = { let java_object = (valueCanBeNull).clone(); java_object.map(|object| object.borrow().downcast_ref::<Vec<Vec<Option<Rc<RefCell<Rectangle>>>>>>().cloned().expect("ClassCastException")).unwrap_or_default() };
            return rectangleArrayOfArrays.clone();
        } else {
            return crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_ARRAY_OF_ARRAYS.with(Clone::clone).clone();
        }
    }
    

    // throws Exception
    pub fn addRectangleArrayOfArrays(&mut self, mut resource: String, mut rectangleArrayOfArrays: Vec<Vec<Option<Rc<RefCell<Rectangle>>>>>) {
        jcall!(self.rectangleArrayOfArraysHashtable).put(crate::java_into_object(resource.clone()), crate::java_into_object(rectangleArrayOfArrays.clone()));
    }
    

    pub fn isFeature(&mut self) -> bool {
        return false;
    }
    

    pub fn isLoadingLevel(&mut self, mut level: i32) -> bool {
        let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
        if level == jcall!(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_ALL.clone(); java_field })).getLevel() {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn toString(&mut self) -> String {
        return jcall!(StringMaker::new()).append({ let java_argument = { let java_type: &str = &std::any::type_name::<Self>(); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }; java_argument }).append(({ let java_field = jcall!(CommonSeps::getInstance()).SEMICOLON.clone(); java_field }).clone()).append(({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone()).append(self.name.clone()).toString();
    }
    

    pub fn getHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return self.hashtable.clone();
    }
    

    pub fn getRectangleHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return self.rectangleHashtable.clone();
    }
    

    pub fn getRectangleArrayOfArraysHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return self.rectangleArrayOfArraysHashtable.clone();
    }
    

    pub fn setInitialized(&mut self, mut initialized: bool) {
        self.initialized = initialized.clone();
    }
    

    pub fn isInitialized(&mut self) -> bool {
        return self.initialized.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn FeatureResourceAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn FeatureResourceAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::resource::ResourceAnimationInterfaceFactoryInterface::ResourceAnimationInterfaceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::resource::ResourceAnimationInterfaceFactoryInterface::ResourceAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::resource::RectangleResourceFactoryInterface::RectangleResourceFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::resource::RectangleResourceFactoryInterface::RectangleResourceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::feature::GameFeatureControlledInterface::GameFeatureControlledInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::GameFeatureControlledInterface::GameFeatureControlledInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::resource::FeatureResourceAnimationInterfaceFactoryInterface::FeatureResourceAnimationInterfaceFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BaseResourceAnimationInterfaceFactoryInterfaceFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            hashtable: None,
            rectangleHashtable: None,
            rectangleArrayOfArraysHashtable: None,
            name: String::new(),
            initialized: false,
        }
    }
}
pub trait BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn: std::any::Any {
    fn as_BaseResourceAnimationInterfaceFactoryInterfaceFactory(&self) -> &BaseResourceAnimationInterfaceFactoryInterfaceFactory;
    fn as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(&mut self) -> &mut BaseResourceAnimationInterfaceFactoryInterfaceFactory;
    fn getName(&mut self) -> String { BaseResourceAnimationInterfaceFactoryInterfaceFactory::getName(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut()) }
    fn init(&mut self, mut level: i32) { BaseResourceAnimationInterfaceFactoryInterfaceFactory::init(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), level) }
    fn initImageCache(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut level: i32) { BaseResourceAnimationInterfaceFactoryInterfaceFactory::initImageCache(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), imageCache, level) }
    #[cfg_attr(debug_assertions, track_caller)]
    fn add(&mut self, mut resource: String, mut animationInterfaceFactoryInterface: Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>>) { BaseResourceAnimationInterfaceFactoryInterfaceFactory::add(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), resource, animationInterfaceFactoryInterface) }
    fn getBasicAnimationInterfaceFactoryInstance(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>> { BaseResourceAnimationInterfaceFactoryInterfaceFactory::getBasicAnimationInterfaceFactoryInstance(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), resource) }
    fn getRectangle(&mut self, mut resource: String) -> Option<Rc<RefCell<Rectangle>>> { BaseResourceAnimationInterfaceFactoryInterfaceFactory::getRectangle(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), resource) }
    fn addRectangle(&mut self, mut resource: String, mut rectangle: Option<Rc<RefCell<Rectangle>>>) { BaseResourceAnimationInterfaceFactoryInterfaceFactory::addRectangle(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), resource, rectangle) }
    fn getRectangleArrayOfArrays(&mut self, mut resource: String) -> Vec<Vec<Option<Rc<RefCell<Rectangle>>>>> { BaseResourceAnimationInterfaceFactoryInterfaceFactory::getRectangleArrayOfArrays(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), resource) }
    fn addRectangleArrayOfArrays(&mut self, mut resource: String, mut rectangleArrayOfArrays: Vec<Vec<Option<Rc<RefCell<Rectangle>>>>>) { BaseResourceAnimationInterfaceFactoryInterfaceFactory::addRectangleArrayOfArrays(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), resource, rectangleArrayOfArrays) }
    fn isFeature(&mut self) -> bool { BaseResourceAnimationInterfaceFactoryInterfaceFactory::isFeature(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut()) }
    fn isLoadingLevel(&mut self, mut level: i32) -> bool { BaseResourceAnimationInterfaceFactoryInterfaceFactory::isLoadingLevel(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), level) }
    fn toString(&mut self) -> String { BaseResourceAnimationInterfaceFactoryInterfaceFactory::toString(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut()) }
    fn getHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { BaseResourceAnimationInterfaceFactoryInterfaceFactory::getHashtable(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut()) }
    fn getRectangleHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { BaseResourceAnimationInterfaceFactoryInterfaceFactory::getRectangleHashtable(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut()) }
    fn getRectangleArrayOfArraysHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { BaseResourceAnimationInterfaceFactoryInterfaceFactory::getRectangleArrayOfArraysHashtable(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut()) }
    fn setInitialized(&mut self, mut initialized: bool) { BaseResourceAnimationInterfaceFactoryInterfaceFactory::setInitialized(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(), initialized) }
    fn isInitialized(&mut self) -> bool { BaseResourceAnimationInterfaceFactoryInterfaceFactory::isInitialized(self.as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut()) }
}
impl BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn for BaseResourceAnimationInterfaceFactoryInterfaceFactory {
    fn as_BaseResourceAnimationInterfaceFactoryInterfaceFactory(&self) -> &BaseResourceAnimationInterfaceFactoryInterfaceFactory { self }
    fn as_BaseResourceAnimationInterfaceFactoryInterfaceFactory_mut(&mut self) -> &mut BaseResourceAnimationInterfaceFactoryInterfaceFactory { self }
}


