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
// package org.allbinary.image.gui
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::image::BufferedImage::BufferedImage;
use crate::java::io::File::File;
// use crate::javax::swing::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::io::file::FileWrapperUtil::FileWrapperUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::media::image::ImagePersistanceUtil::ImagePersistanceUtil;
use crate::org::allbinary::media::image::ImageProcessorInput::ImageProcessorInput;
use crate::org::allbinary::media::image::ImageProcessorInputCompositeInterface::ImageProcessorInputCompositeInterface;
use crate::org::allbinary::media::image::ImageStrings::ImageStrings;
use crate::org::allbinary::media::image::ImageUnifierCell::ImageUnifierCell;
use crate::org::allbinary::media::image::ImageUnifierProperties::ImageUnifierProperties;
use crate::org::allbinary::media::image::ImageUnifierUtil::ImageUnifierUtil;
use crate::org::allbinary::media::image::ImageUtil::ImageUtil;
use crate::org::allbinary::media::image::ImagesRatioUtil::ImagesRatioUtil;
use crate::org::allbinary::string::CommonPhoneStrings::CommonPhoneStrings;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
// use crate::java::awt::Dimension::Dimension;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::java::awt::event::KeyAdapter::KeyAdapter;
use crate::java::awt::event::KeyEvent::KeyEvent;
// use crate::java::beans::PropertyChangeEvent::PropertyChangeEvent;
// use crate::java::beans::PropertyChangeListener::PropertyChangeListener;
// use crate::javax::swing::GroupLayout::GroupLayout;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::JList::JList;
// use crate::javax::swing::JPanel::JPanel;
// use crate::javax::swing::JScrollPane::JScrollPane;
// use crate::javax::swing::JTextField::JTextField;
// use crate::javax::swing::LayoutStyle::LayoutStyle;
use crate::java::lang::Exception::*;
use super::ImageIconUnique::ImageIconUnique;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ImageUnifierJPanel {
    pub base: JPanel,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub imageStrings: Option<Rc<RefCell<ImageStrings>>>,
    pub imagesRatioUtil: Option<Rc<RefCell<ImagesRatioUtil>>>,
    pub imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>,
    pub icon: Vec<Option<Rc<RefCell<ImageIconUnique>>>>,
    pub imageUnifierProperties: Option<Rc<RefCell<ImageUnifierProperties>>>,
    pub result: Option<Rc<RefCell<BufferedImage>>>,
    pub isImageFillIn: bool,
    pub avgRatioJTextField: Option<Rc<RefCell<JTextField>>>,
    pub cellHeightJTextField: Option<Rc<RefCell<JTextField>>>,
    pub cellRatioJTextField: Option<Rc<RefCell<JTextField>>>,
    pub cellWidthJTextField: Option<Rc<RefCell<JTextField>>>,
    pub columnsJTextField: Option<Rc<RefCell<JTextField>>>,
    pub downJButton: Option<Rc<RefCell<JButton>>>,
    pub fudgeItJButton: Option<Rc<RefCell<JButton>>>,
    pub imageJList: Option<Rc<RefCell<JList>>>,
    pub jButton1: Option<Rc<RefCell<JButton>>>,
    pub jButton2: Option<Rc<RefCell<JButton>>>,
    pub jButtonOrder: Option<Rc<RefCell<JButton>>>,
    pub jLabel1: Option<Rc<RefCell<JLabel>>>,
    pub jLabel2: Option<Rc<RefCell<JLabel>>>,
    pub jLabel3: Option<Rc<RefCell<JLabel>>>,
    pub jLabel4: Option<Rc<RefCell<JLabel>>>,
    pub jLabel5: Option<Rc<RefCell<JLabel>>>,
    pub jLabel6: Option<Rc<RefCell<JLabel>>>,
    pub jPanel1: Option<Rc<RefCell<JPanel>>>,
    pub jScrollPane1: Option<Rc<RefCell<JScrollPane>>>,
    pub jScrollPane2: Option<Rc<RefCell<JScrollPane>>>,
    pub rowsJTextField: Option<Rc<RefCell<JTextField>>>,
    pub upJButton: Option<Rc<RefCell<JButton>>>,
}

impl ImageProcessorInputCompositeInterface for ImageUnifierJPanel {
    fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> { Self::getImageProcessorInput(self) }
    fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) { Self::setImageProcessorInput(self, imageProcessorInput) }
}

impl ImageUnifierJPanel {
    

    pub fn new_struct(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            logUtil: None,
            commonStrings: None,
            imageStrings: None,
            imagesRatioUtil: None,
            imageProcessorInput: None,
            icon: Vec::new(),
            imageUnifierProperties: None,
            result: None,
            isImageFillIn: false,
            avgRatioJTextField: None,
            cellHeightJTextField: None,
            cellRatioJTextField: None,
            cellWidthJTextField: None,
            columnsJTextField: None,
            downJButton: None,
            fudgeItJButton: None,
            imageJList: None,
            jButton1: None,
            jButton2: None,
            jButtonOrder: None,
            jLabel1: None,
            jLabel2: None,
            jLabel3: None,
            jLabel4: None,
            jLabel5: None,
            jLabel6: None,
            jPanel1: None,
            jScrollPane1: None,
            jScrollPane2: None,
            rowsJTextField: None,
            upJButton: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.imageStrings = ImageStrings::getInstance();
        this.imagesRatioUtil = ImagesRatioUtil::getInstance();
        this.isImageFillIn = true;
        this.initComponents();
        this.setImageProcessorInput(imageProcessorInput.clone());
        this
    }

    pub fn new(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(imageProcessorInput))))
    }
    

    pub fn init(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>> = self.getImageProcessorInput();
            let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(imageProcessorInput).getBufferedImageArray();
            self.icon = { let java_value = (vec![None; ((bufferedImageArray.len() as i32)) as usize]).clone(); java_value };
            let mut defaultListModel: Option<Rc<RefCell<DefaultListModel>>> = DefaultListModel::new();
            for index in (0..(bufferedImageArray.len() as i32)) {
                let mut width: f64 = jcall!(bufferedImageArray[(index) as usize]).getWidth();
                let mut height: f64 = jcall!(bufferedImageArray[(index) as usize]).getHeight();
                let mut newWidth: i32 = 52;
                let mut oldRatio: f64 = width / height;
                let mut newHeight: i32 = (((((newWidth) as f64) / oldRatio)) as i32);
                let mut iconBufferedImage: Option<Rc<RefCell<BufferedImage>>> = jcall!(ImageUtil::getInstance()).createBufferedImage(bufferedImageArray[(index) as usize].clone(), newWidth.clone(), newHeight.clone(), true);
                { let java_index = (index) as usize; self.icon[java_index] = ImageIconUnique::new(iconBufferedImage.clone(), index.clone()); };
                jcall!(defaultListModel).addElement(self.icon[(index) as usize].clone());
            }
            jcall!(self.imageJList).setModel(defaultListModel.clone());
            self.updateOnPropertiesChange();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn updateImage(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(self.getImageProcessorInput()).getBufferedImageArray();
            let mut tempBufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = vec![None; ((bufferedImageArray.len() as i32)) as usize];
            for index in (0..(bufferedImageArray.len() as i32)) {
                let mut indexedImageIcon: Option<Rc<RefCell<ImageIconUnique>>> = (jcall!(jcall!(self.imageJList).getModel()).getElementAt(index.clone())).clone();
                let mut bufferedImage: Option<Rc<RefCell<BufferedImage>>> = jcall!(ImageUtil::getInstance()).createBufferedImage(bufferedImageArray[(jcall!(indexedImageIcon).getId()) as usize].clone(), jcall!(jcall!(self.imageUnifierProperties).getImageUnifierCell()).getWidth(), jcall!(jcall!(self.imageUnifierProperties).getImageUnifierCell()).getHeight(), false);
                tempBufferedImageArray[(index) as usize] = bufferedImage.clone();
            }
            let mut totalImages: i32 = (jcall!(self.imageUnifierProperties).getRows()).unwrap() * (jcall!(self.imageUnifierProperties).getColumns()).unwrap();
            let mut averageRatio: f64 = jcall!(self.imagesRatioUtil).getAverage(tempBufferedImageArray.clone(), totalImages.clone());
            let mut averageRatioString: String = (Some((averageRatio.clone()) as f64)).expect("NullPointerException").to_string();
            if (averageRatioString.chars().count() as i32) > 4 {
                averageRatioString = { let java_value = (averageRatioString[(0) as usize..(4) as usize].to_string()).clone(); java_value };
            }
            jcall!(self.avgRatioJTextField).setText(averageRatioString.clone());
            jcall!(self.fudgeItJButton).setEnabled(false);
            if !jcall!(self.imagesRatioUtil).isEqual(tempBufferedImageArray.clone(), totalImages.clone()) {
                if self.isImageFillIn {
                    jcall!(self.fudgeItJButton).setEnabled(true);
                }
            }
            self.updateImage1(tempBufferedImageArray.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("updateImage"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn updateImageWithFudgedImages(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(self.getImageProcessorInput()).getBufferedImageArray();
            let mut tempBufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = vec![None; ((bufferedImageArray.len() as i32)) as usize];
            for index in (0..(bufferedImageArray.len() as i32)) {
                let mut indexedImageIcon: Option<Rc<RefCell<ImageIconUnique>>> = (jcall!(jcall!(self.imageJList).getModel()).getElementAt(index.clone())).clone();
                let mut bufferedImage: Option<Rc<RefCell<BufferedImage>>> = jcall!(ImageUtil::getInstance()).createBufferedImage(bufferedImageArray[(jcall!(indexedImageIcon).getId()) as usize].clone(), jcall!(jcall!(self.imageUnifierProperties).getImageUnifierCell()).getWidth(), jcall!(jcall!(self.imageUnifierProperties).getImageUnifierCell()).getHeight(), false);
                tempBufferedImageArray[(index) as usize] = bufferedImage.clone();
            }
            let mut totalImages: i32 = (jcall!(self.imageUnifierProperties).getRows()).unwrap() * (jcall!(self.imageUnifierProperties).getColumns()).unwrap();
            let mut averageRatio: f64 = jcall!(self.imagesRatioUtil).getAverage(tempBufferedImageArray.clone(), totalImages.clone());
            let mut fudgedBufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(self.imagesRatioUtil).fudge3(tempBufferedImageArray.clone(), totalImages.clone(), averageRatio.clone());
            self.updateImage1(fudgedBufferedImageArray.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("updateImageWithFudgedImages"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn updateImage1(&mut self, mut tempBufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>>) {
        self.result = { let java_value = (jcall!(ImageUnifierUtil::getInstance()).getImage(tempBufferedImageArray.clone(), self.imageUnifierProperties.clone())).clone(); java_value };
        let mut image: Option<Rc<RefCell<Icon>>> = ImageIcon::new(self.result.clone());
        let mut label: Option<Rc<RefCell<JLabel>>> = JLabel::new(image.clone());
        jcall!(jcall!(self.jScrollPane2).getViewport()).add(label.clone());
        self.updateUI();
    }
    

    pub fn updateOnPropertiesChange(&mut self) {
        if jcall!(jcall!(self.rowsJTextField).getText()).length() > 0 && jcall!(jcall!(self.columnsJTextField).getText()).length() > 0 && jcall!(jcall!(self.cellWidthJTextField).getText()).length() > 0 && jcall!(jcall!(self.cellHeightJTextField).getText()).length() > 0 {
            self.imageUnifierProperties = ImageUnifierProperties::new();
            { let java_receiver = self.imageUnifierProperties.clone(); let java_arguments = (Some((jcall!(self.rowsJTextField).getText()) as i32),); jcall!(java_receiver).setRows(java_arguments.0); };
            { let java_receiver = self.imageUnifierProperties.clone(); let java_arguments = (Some((jcall!(self.columnsJTextField).getText()) as i32),); jcall!(java_receiver).setColumns(java_arguments.0); };
            let mut imageUnifierCell: Option<Rc<RefCell<ImageUnifierCell>>> = ImageUnifierCell::new(Some((jcall!(self.cellWidthJTextField).getText()) as i32), Some((jcall!(self.cellHeightJTextField).getText()) as i32));
            jcall!(self.imageUnifierProperties).setImageUnifierCell(imageUnifierCell.clone());
            let mut cellRatio: f64 = (((jcall!(imageUnifierCell).getWidth()) as f64) / (((jcall!(imageUnifierCell).getHeight()).unwrap()) as f64));
            let mut cellRatioString: String = (Some((cellRatio.clone()) as f64)).expect("NullPointerException").to_string();
            if (cellRatioString.chars().count() as i32) > 4 {
                cellRatioString = { let java_value = (cellRatioString[(0) as usize..(4) as usize].to_string()).clone(); java_value };
            }
            jcall!(self.cellRatioJTextField).setText(cellRatioString.clone());
            self.updateImage();
        }
    }
    

    pub fn initComponents(&mut self) {
        let mut commonPhoneStrings: Option<Rc<RefCell<CommonPhoneStrings>>> = CommonPhoneStrings::getInstance();
        self.jScrollPane1 = JScrollPane::new();
        self.imageJList = JList::new();
        self.jScrollPane2 = JScrollPane::new();
        self.jPanel1 = JPanel::new();
        self.jButton1 = JButton::new();
        self.upJButton = JButton::new();
        self.downJButton = JButton::new();
        self.fudgeItJButton = JButton::new();
        self.jLabel2 = JLabel::new();
        self.columnsJTextField = JTextField::new();
        self.jLabel1 = JLabel::new();
        self.rowsJTextField = JTextField::new();
        self.jLabel3 = JLabel::new();
        self.cellWidthJTextField = JTextField::new();
        self.jLabel4 = JLabel::new();
        self.cellHeightJTextField = JTextField::new();
        self.jLabel5 = JLabel::new();
        self.cellRatioJTextField = JTextField::new();
        self.jLabel6 = JLabel::new();
        self.avgRatioJTextField = JTextField::new();
        self.jButton2 = JButton::new();
        self.jButtonOrder = JButton::new();
        self.setMinimumSize(Dimension::new(500, 375));
        self.setPreferredSize(Dimension::new(0, 0));
        jcall!(self.imageJList).setMinimumSize(Dimension::new(50, 0));
        jcall!(self.jScrollPane1).setViewportView(self.imageJList.clone());
        jcall!(self.jButton1).setText(String::from("Save"));
        jcall!(self.jButton1).addActionListener(ImageUnifierJPanelAnonymous12::new(self as *const Self as *mut Self, None));
        jcall!(self.upJButton).setText(String::from("Up"));
        jcall!(self.upJButton).addActionListener(ImageUnifierJPanelAnonymous11::new(self as *const Self as *mut Self, None));
        jcall!(self.downJButton).setText(String::from("Down"));
        jcall!(self.downJButton).addActionListener(ImageUnifierJPanelAnonymous10::new(self as *const Self as *mut Self, None));
        jcall!(self.fudgeItJButton).setText(String::from("Fudge It!"));
        jcall!(self.fudgeItJButton).addActionListener(ImageUnifierJPanelAnonymous9::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel2).setText(String::from("Columns:"));
        jcall!(self.columnsJTextField).setText(({ let java_field = jcall!(commonPhoneStrings).TWO.clone(); java_field }).clone());
        jcall!(self.columnsJTextField).addActionListener(ImageUnifierJPanelAnonymous8::new(self as *const Self as *mut Self, None));
        jcall!(self.columnsJTextField).addPropertyChangeListener(ImageUnifierJPanelAnonymous7::new(self as *const Self as *mut Self, None));
        jcall!(self.columnsJTextField).addKeyListener(ImageUnifierJPanelAnonymous6::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel1).setText(String::from("Rows:"));
        jcall!(self.rowsJTextField).setText(({ let java_field = jcall!(commonPhoneStrings).TWO.clone(); java_field }).clone());
        jcall!(self.rowsJTextField).addActionListener(ImageUnifierJPanelAnonymous5::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel3).setText(String::from("Cell Width:"));
        jcall!(self.cellWidthJTextField).setText(String::from("200"));
        jcall!(self.cellWidthJTextField).addActionListener(ImageUnifierJPanelAnonymous4::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel4).setText(String::from("Cell Height:"));
        jcall!(self.cellHeightJTextField).setText(String::from("150"));
        jcall!(self.cellHeightJTextField).addActionListener(ImageUnifierJPanelAnonymous3::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel5).setText(String::from("Cell Ratio:"));
        jcall!(self.cellRatioJTextField).setEditable(false);
        jcall!(self.jLabel6).setText(String::from("Avg Image Ratio:"));
        jcall!(self.avgRatioJTextField).setEditable(false);
        jcall!(self.jButton2).setText(({ let java_field = jcall!(self.commonStrings).UPDATE.clone(); java_field }).clone());
        jcall!(self.jButton2).addActionListener(ImageUnifierJPanelAnonymous2::new(self as *const Self as *mut Self, None));
        jcall!(self.jButtonOrder).setText(String::from("Order"));
        jcall!(self.jButtonOrder).addActionListener(ImageUnifierJPanelAnonymous1::new(self as *const Self as *mut Self, None));
        let mut jPanel1Layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.jPanel1.clone());
        jcall!(self.jPanel1).setLayout(jPanel1Layout.clone());
        jcall!(jPanel1Layout).setHorizontalGroup(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).TRAILING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(jcall!(jPanel1Layout).createSequentialGroup()).addContainerGap()).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).TRAILING.clone(); java_field }).clone())).addComponent(self.jButton1.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jPanel1Layout).createSequentialGroup()).addComponent(self.upJButton.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), 71, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone(), 10, i16::MAX.clone())).addComponent(self.downJButton.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), 70, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addComponent(self.fudgeItJButton.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(jPanel1Layout).createSequentialGroup()).addComponent(self.jLabel3.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone(), 99, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(jPanel1Layout).createSequentialGroup()).addComponent(self.jLabel4.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone(), 96, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addComponent(self.avgRatioJTextField.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addComponent(self.jLabel6.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addComponent(self.cellRatioJTextField.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addComponent(self.jLabel5.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addComponent(self.cellHeightJTextField.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addComponent(self.cellWidthJTextField.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addComponent(self.jButton2.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone())).addGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(jcall!(jPanel1Layout).createSequentialGroup()).addGroup(jcall!(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addComponent(self.jLabel2.clone())).addComponent(self.jLabel1.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addComponent(self.rowsJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 103, i16::MAX.clone())).addGroup(jcall!(jcall!(jcall!(jPanel1Layout).createSequentialGroup()).addComponent(self.columnsJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 102, i16::MAX.clone())).addGap(1, 1, 1))))).addComponent(self.jButtonOrder.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 151, i16::MAX.clone()))).addContainerGap()));
        jcall!(jPanel1Layout).setVerticalGroup(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jPanel1Layout).createSequentialGroup()).addContainerGap()).addComponent(self.jButton1.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.upJButton.clone())).addComponent(self.downJButton.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jButtonOrder.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.fudgeItJButton.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.jLabel2.clone())).addComponent(self.columnsJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.jLabel1.clone())).addComponent(self.rowsJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jLabel3.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.cellWidthJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jLabel4.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.cellHeightJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jButton2.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jLabel5.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), i16::MAX.clone())).addComponent(self.cellRatioJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addGap(7, 7, 7)).addComponent(self.jLabel6.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.avgRatioJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addGap(66, 66, 66)));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(None /* Java this: a &mut self method has no Rc of itself */);
        self.setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addComponent(self.jScrollPane1.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), 84, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jPanel1.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jScrollPane2.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 527, i16::MAX.clone())));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).TRAILING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(layout).createSequentialGroup()).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).TRAILING.clone(); java_field }).clone())).addComponent(self.jPanel1.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), 0, 445, i16::MAX.clone())).addComponent(self.jScrollPane2.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 445, i16::MAX.clone())).addComponent(self.jScrollPane1.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 445, i16::MAX.clone()))).addContainerGap()));
    }
    

    pub fn jButton2ActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateOnPropertiesChange();
    }
    

    pub fn columnsJTextFieldKeyPressed(&mut self, mut evt: Option<Rc<RefCell<KeyEvent>>>) {
    }
    

    pub fn columnsJTextFieldKeyTyped(&mut self, mut evt: Option<Rc<RefCell<KeyEvent>>>) {
    }
    

    pub fn columnsJTextFieldPropertyChange(&mut self, mut evt: Option<Rc<RefCell<PropertyChangeEvent>>>) {
    }
    

    pub fn fudgeItJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateImageWithFudgedImages();
    }
    

    pub fn cellHeightJTextFieldActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateOnPropertiesChange();
    }
    

    pub fn cellWidthJTextFieldActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateOnPropertiesChange();
    }
    

    pub fn columnsJTextFieldActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateOnPropertiesChange();
    }
    

    pub fn rowsJTextFieldActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateOnPropertiesChange();
    }
    

    pub fn jButton1ActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut fileArray: Vec<Option<Rc<RefCell<File>>>> = jcall!(self.imageProcessorInput).getFiles();
            let mut file: Option<Rc<RefCell<File>>> = fileArray[(0) as usize].clone();
            let mut filePath: String = jcall!(file).getAbsolutePath();
            let mut extensionIndex: i32 = filePath.find(&({ let java_field = jcall!(self.imageStrings).PNG_EXTENSION.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1);
            filePath = { let java_value = (jcall!(StringMaker::new()).append(filePath[(0) as usize..(extensionIndex) as usize].to_string()).append(({ let java_field = jcall!(CommonSeps::getInstance()).UNDERSCORE.clone(); java_field }).clone()).appendint(((jcall!(self.imageUnifierProperties).getColumns()) as i32)).append(String::from("_By_")).appendint(((jcall!(self.imageUnifierProperties).getRows()) as i32)).append(String::from("_Unified")).append(({ let java_field = jcall!(self.imageStrings).PNG_EXTENSION.clone(); java_field }).clone()).toString()).clone(); java_value };
            { let java_receiver = self.logUtil.clone(); let java_arguments = (format!("{}{}", String::from("New File Path: "), filePath), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            let mut outputFile: Option<Rc<RefCell<File>>> = File::new1(filePath.clone());
            jcall!(ImagePersistanceUtil::getInstance()).saveWithBatik(FileWrapperUtil::wrapFile(outputFile.clone()), self.result.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("jButton1ActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn downJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        let mut index: i32 = jcall!(self.imageJList).getSelectedIndex();
        let mut defaultListModel: Option<Rc<RefCell<DefaultListModel>>> = (jcall!(self.imageJList).getModel()).clone() /* as DefaultListModel */;
        if index >= 0 && index + 1 < jcall!(defaultListModel).size() {
            let mut indexedImageIcon: Option<Rc<RefCell<ImageIconUnique>>> = (jcall!(defaultListModel).remove(index.clone())).clone();
            jcall!(defaultListModel).insertElementAt(indexedImageIcon.clone(), index + 1);
            jcall!(self.imageJList).setSelectedIndex(index + 1);
            self.updateImage();
        }
    }
    

    pub fn upJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        let mut index: i32 = jcall!(self.imageJList).getSelectedIndex();
        if index > 0 {
            let mut defaultListModel: Option<Rc<RefCell<DefaultListModel>>> = (jcall!(self.imageJList).getModel()).clone() /* as DefaultListModel */;
            let mut indexedImageIcon: Option<Rc<RefCell<ImageIconUnique>>> = (jcall!(defaultListModel).remove(index.clone())).clone();
            jcall!(defaultListModel).insertElementAt(indexedImageIcon.clone(), index - 1);
            jcall!(self.imageJList).setSelectedIndex(index - 1);
            self.updateImage();
        }
    }
    

    pub fn jButtonOrderActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        let mut defaultListModel: Option<Rc<RefCell<DefaultListModel>>> = (jcall!(self.imageJList).getModel()).clone() /* as DefaultListModel */;
        let mut size: i32 = jcall!(defaultListModel).size();
        let mut last: i32 = size - 1;
        for index in (0..=last).rev() {
            let mut indexedImageIcon: Option<Rc<RefCell<ImageIconUnique>>> = (jcall!(defaultListModel).remove(last.clone())).clone();
            jcall!(defaultListModel).insertElementAt(indexedImageIcon.clone(), last - index);
        }
        if size > 0 {
            jcall!(self.imageJList).setSelectedIndex(0);
            self.updateImage();
        }
    }
    

    pub fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> {
        return self.imageProcessorInput.clone();
    }
    

    pub fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) {
        self.imageProcessorInput = imageProcessorInput.clone();
        self.init();
    }
}
impl std::ops::Deref for ImageUnifierJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous1 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous1 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).jButtonOrderActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous1 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous2 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).jButton2ActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous3 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous3 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).cellHeightJTextFieldActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous3 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous4 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous4 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).cellWidthJTextFieldActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous4 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous5 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous5 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).rowsJTextFieldActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous5 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous5 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous6 {
    pub base: KeyAdapter,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous6 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: KeyAdapter::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn keyPressed(&mut self, mut evt: Option<Rc<RefCell<KeyEvent>>>) {
            (unsafe { &mut *self.jouter }).columnsJTextFieldKeyPressed(evt.clone());
        }
        

        pub fn keyTyped(&mut self, mut evt: Option<Rc<RefCell<KeyEvent>>>) {
            (unsafe { &mut *self.jouter }).columnsJTextFieldKeyTyped(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous6 {
    type Target = KeyAdapter;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous6 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous7 {
    pub base: PropertyChangeListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous7 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: PropertyChangeListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn propertyChange(&mut self, mut evt: Option<Rc<RefCell<PropertyChangeEvent>>>) {
            (unsafe { &mut *self.jouter }).columnsJTextFieldPropertyChange(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous7 {
    type Target = PropertyChangeListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous7 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous8 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous8 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).columnsJTextFieldActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous8 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous8 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous9 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous9 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).fudgeItJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous9 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous9 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous10 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous10 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).downJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous10 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous10 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous11 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous11 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).upJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous11 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous11 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageUnifierJPanelAnonymous12 {
    pub base: ActionListener,
    pub jouter: *mut ImageUnifierJPanel,
    pub jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>,
}


impl ImageUnifierJPanelAnonymous12 {

    pub fn new_struct(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageUnifierJPanel, jouter_rc: Option<Rc<RefCell<ImageUnifierJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).jButton1ActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageUnifierJPanelAnonymous12 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageUnifierJPanelAnonymous12 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



