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
use crate::org::allbinary::animation::resource::FeatureResourceAnimationInterfaceFactoryInterface::FeatureResourceAnimationInterfaceFactoryInterface;
use crate::org::allbinary::game::configuration::GameConfigurationCentral::GameConfigurationCentral;
use crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactory;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::RectangleFactory::RectangleFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::ProceduralAnimationInterfaceFactoryInterface::ProceduralAnimationInterfaceFactoryInterface;
use super::AnimationInterfaceFactoryInterface::AnimationInterfaceFactoryInterface;
use super::BasicAnimationInterfaceFactoryInterface::BasicAnimationInterfaceFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct FeaturedAnimationInterfaceFactoryInterfaceFactory {
    pub base: FeaturedResourceFactory,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of FeaturedAnimationInterfaceFactoryInterfaceFactory
impl crate::java::lang::JavaCycles::JavaTrace for FeaturedAnimationInterfaceFactoryInterfaceFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static mut FeaturedAnimationInterfaceFactoryInterfaceFactory_INSTANCE: std::cell::LazyCell<Option<Rc<RefCell<FeaturedAnimationInterfaceFactoryInterfaceFactory>>>> = std::cell::LazyCell::new(|| FeaturedAnimationInterfaceFactoryInterfaceFactory::new());

impl FeaturedAnimationInterfaceFactoryInterfaceFactory {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: FeaturedResourceFactory::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<FeaturedAnimationInterfaceFactoryInterfaceFactory>>> {
        return unsafe { FeaturedAnimationInterfaceFactoryInterfaceFactory_INSTANCE.clone() }.clone();
    }
    

    // throws Exception
    pub fn getRectangle(&mut self, mut resource: String) -> Option<Rc<RefCell<Rectangle>>> {
        return self.getRectangleXY(resource.clone(), 0, 0);
    }
    

    // throws Exception
    pub fn getRectangleXY(&mut self, mut resource: String, mut x: i32, mut y: i32) -> Option<Rc<RefCell<Rectangle>>> {
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.getList();
        let mut scale: i32 = ((jcall!(({ let java_field = jcall!(GameConfigurationCentral::getInstance()).SCALE.clone(); java_field })).getValue()).unwrap() as i32);
        let mut size: i32 = jcall!(self.getList()).size();
        for index in (0..size) {
            let mut featureInterface: Option<Rc<RefCell<dyn FeatureResourceAnimationInterfaceFactoryInterface>>> = { let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn FeatureResourceAnimationInterfaceFactoryInterface>>>>().expect("ClassCastException").clone() }) };
            if jcall!(featureInterface).isFeature() {
                let mut rectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(featureInterface).getRectangle(resource.clone());
                if !match (&rectangle, &crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_SINGLETON.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    return Rectangle::new({ let java_argument = jcall!(pointFactory).createXY(x.clone(), y.clone()); java_argument }, { let java_argument = ((jcall!(rectangle).getWidth() * scale) >> 1).clone(); java_argument }, { let java_argument = ((jcall!(rectangle).getHeight() * scale) >> 1).clone(); java_argument });
                }
            }
        }
        panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(StringMaker::new()).append(String::from("No rectangle available for current feature selection or Resource: ")).append(resource.clone()).toString(); java_argument })));
    }
    

    // throws Exception
    pub fn getProcedural(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn ProceduralAnimationInterfaceFactoryInterface>>> {
        return { let source = (self.getBasicAnimationInterfaceFactoryInstance(resource.clone())).clone(); source.as_ref().map(|reference| crate::java::lang::JavaSelf::java_interface_cast::<dyn ProceduralAnimationInterfaceFactoryInterface, _>(&source).unwrap_or_else(|| panic!("ClassCastException: {} cannot be cast to ProceduralAnimationInterfaceFactoryInterface", crate::java::lang::Object::JavaObjectToString::toString(&mut *reference.borrow_mut())))) };
    }
    

    // throws Exception
    pub fn get(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn AnimationInterfaceFactoryInterface>>> {
        return { let source = (self.getBasicAnimationInterfaceFactoryInstance(resource.clone())).clone(); source.as_ref().map(|reference| crate::java::lang::JavaSelf::java_interface_cast::<dyn AnimationInterfaceFactoryInterface, _>(&source).unwrap_or_else(|| panic!("ClassCastException: {} cannot be cast to AnimationInterfaceFactoryInterface", crate::java::lang::Object::JavaObjectToString::toString(&mut *reference.borrow_mut())))) };
    }
    

    // throws Exception
    pub fn getBasicAnimationInterfaceFactoryInstance(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>> {
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.getList();
        let mut resourceTypeAvailableList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut size: i32 = jcall!(self.getList()).size();
        let mut featureInterface: Option<Rc<RefCell<dyn FeatureResourceAnimationInterfaceFactoryInterface>>> = None;
        let mut animationInterfaceFactoryInterface: Option<Rc<RefCell<dyn BasicAnimationInterfaceFactoryInterface>>> = None;
        for index in (0..size) {
            featureInterface = { let java_value = ({ let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn FeatureResourceAnimationInterfaceFactoryInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            if jcall!(featureInterface).isFeature() {
                jcall!(resourceTypeAvailableList).add(crate::java::lang::JavaSelf::java_box_reference(featureInterface.clone()));
                animationInterfaceFactoryInterface = { let java_value = (jcall!(featureInterface).getBasicAnimationInterfaceFactoryInstance(resource.clone())).clone(); java_value };
                if !match (&animationInterfaceFactoryInterface, &unsafe { crate::org::allbinary::animation::NullAnimationFactory::NullAnimationFactory_NULL_NOT_FOR_USE_ANIMATION_FACTORY.clone() }) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    return animationInterfaceFactoryInterface.clone();
                }
            }
        }
        if jcall!(resourceTypeAvailableList).size() > 0 {
            let mut NO_ANIMATION_AVAILABLE_FROM: String = String::from("No animation available from: ");
            let mut FOR_FACTORIES: String = String::from(" factories: ");
            let mut FOR_RESOURCE: String = String::from(" for Resource: ");
            let mut HAS_KEY: String = String::from(" has: ");
            let mut RESOURCES_LABEL: String = String::from(" resources ");
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(NO_ANIMATION_AVAILABLE_FROM.clone());
            jcall!(stringBuffer).appendint(jcall!(resourceTypeAvailableList).size());
            jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).FORWARD_SLASH.clone(); java_field }).clone());
            jcall!(stringBuffer).appendint(size.clone());
            jcall!(stringBuffer).append(FOR_FACTORIES.clone());
            let mut size2: i32 = jcall!(resourceTypeAvailableList).size();
            for index in (0..size2) {
                jcall!(stringBuffer).append({ let java_argument = { let java_object = (jcall!(resourceTypeAvailableList).get(index.clone())).clone(); let value = jcall!(java_object); let value = value.as_ref(); if let Some(text) = value.downcast_ref::<String>() { text.clone() } else if let Some(number) = value.downcast_ref::<i32>() { number.to_string() } else if let Some(number) = value.downcast_ref::<i64>() { number.to_string() } else if let Some(number) = value.downcast_ref::<f64>() { number.to_string() } else if let Some(number) = value.downcast_ref::<f32>() { number.to_string() } else { format!("{:?}", value.type_id()) } }; java_argument });
                jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).COMMA_SEP.clone(); java_field }).clone());
            }
            jcall!(stringBuffer).append(FOR_RESOURCE.clone());
            jcall!(stringBuffer).append(resource.clone());
            for index in (0..size) {
                jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).NEW_LINE.clone(); java_field }).clone());
                featureInterface = { let java_value = ({ let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn FeatureResourceAnimationInterfaceFactoryInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
                if jcall!(featureInterface).isFeature() {
                    jcall!(stringBuffer).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(featureInterface.clone())); java_argument });
                    jcall!(stringBuffer).append(HAS_KEY.clone());
                    jcall!(stringBuffer).appendint({ let java_argument = jcall!(jcall!(featureInterface).getHashtable()).size(); java_argument });
                    jcall!(stringBuffer).append(RESOURCES_LABEL.clone());
                }
            }
            panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(stringBuffer).toString(); java_argument })));
        } else {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            for index in (0..size) {
                featureInterface = { let java_value = ({ let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn FeatureResourceAnimationInterfaceFactoryInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
                jcall!(stringBuffer).append({ let java_argument = jcall!(featureInterface).toString(); java_argument });
                jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone());
            }
            let mut result: String = jcall!(stringBuffer).toString();
            { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(stringBuffer).append(String::from("No feature resource type available for Resource: ")).append(resource.clone()).append(String::from(" Resource Factories Available: ")).append(result.clone()).toString(); java_argument })));
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " FeaturedAnimationInterfaceFactoryInterfaceFactory FeaturedResourceFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " FeaturedAnimationInterfaceFactoryInterfaceFactory FeaturedResourceFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>>));
        }
        this
    }
}
impl std::ops::Deref for FeaturedAnimationInterfaceFactoryInterfaceFactory {
    type Target = FeaturedResourceFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for FeaturedAnimationInterfaceFactoryInterfaceFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn for FeaturedAnimationInterfaceFactoryInterfaceFactory {
    fn as_FeaturedResourceFactory(&self) -> &crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactory { &self.base }
    fn as_FeaturedResourceFactory_mut(&mut self) -> &mut crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactory { &mut self.base }
}


